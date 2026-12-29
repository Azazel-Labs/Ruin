// What a firefly does each frame, on the GPU: the Custom HLSL of the Niagara module /Game/Fireflies/Swarm.
// Scripts/make_look.py puts it there: run that after a change here.
//
// Each firefly has a home on the page: a point on a letter or a line of it (Source/Fireflies/FireflyHomes.h). The page moves
// its shapes, makes them bigger and colors them, and has others when it shows another screen; the firefly flies to where
// its home is now and glows in that shape's color. A shape's element can come out of the page (`--lift`), and they with it.
//
// In:  Homes, Shapes (each firefly's place on its shape, and each shape's on the page), Position, Velocity, Perch, UniqueID, DeltaTime, Time,
//      Origin, AxisX, AxisY (the page's middle, and its width and height as vectors), Gather, Restless, Roamers, Size,
//      Glow, Pointer (a place, and how much it matters), Pulse (a place, and seconds since the press), Meadow, MeadowSize
// Out: OutPosition, OutVelocity, OutPerch, OutColor, OutSize, OutTurn, OutLook
//
// Perch is where on the page it sits: u, v, nothing, and how settled it is (under 0 before its first frame).

struct FDice
{
	uint State;
	void Shake(uint A, uint B)
	{
		State = A * 2654435769u ^ B;
		State = (State ^ (State >> 16u)) * 0x45d9f3bu;
		State = (State ^ (State >> 16u)) * 0x45d9f3bu;
		State ^= State >> 16u;
	}
	float Roll()
	{
		State = State * 747796405u + 2891336453u;
		uint Word = ((State >> ((State >> 28u) + 4u)) ^ State) * 277803737u;
		return float((Word >> 22u) ^ Word) * 2.3283064e-10;
	}
	float3 Point() { float A = Roll(); float B = Roll(); float C = Roll(); return float3(A, B, C); }
};

// One firefly's own nature, the same every frame, and this frame's luck.
FDice Self;
Self.Shake(uint(UniqueID), 77u);
FDice Luck;
Luck.Shake(uint(UniqueID), asuint(Time));

float Step = clamp(DeltaTime, 0.0001, 0.05);
bool Lead = uint(UniqueID) == 0u;
bool Roams = Self.Roll() < Roamers && !Lead;
bool Called = Self.Roll() < Gather;
float Pace = lerp(0.7, 1.35, Self.Roll());
float Phase = Self.Roll() * 6.2831853;
float Beat = lerp(0.6, 1.4, Self.Roll());
float Big = lerp(0.75, 1.3, Self.Roll());
float3 Own = Self.Point();
float3 Out = normalize(cross(AxisY, AxisX));

float3 At = Position;
float3 V = Velocity;
float4 Sits = Perch;
if (Sits.w < 0)
{
	At = Meadow + (Own - 0.5) * MeadowSize;
	V = (Luck.Point() - 0.5) * 30;
	Sits = float4(0.5, 0.5, 0, 0);
}

// Its home: a point on one of the page's shapes, and where that shape is now. Lit is the shape's color.
float4 Lit = 0;
float Lift = 0;
uint Row = uint(UniqueID) / 200u;
float2 Seat = (float2(uint(UniqueID) - Row * 200u, Row) + 0.5) / 200;
float4 Home01 = 0;
Homes.SampleTexture2D(Seat, 0, Home01);
bool Seated = Called && !Roams && !Lead && Home01.w > 0;
if (Seated)
{
	float Line = (Home01.z + 0.5) / 512;
	float4 Axes = 0;
	float4 Corner = 0;
	Shapes.SampleTexture2D(float2(0.125, Line), 0, Axes);
	Shapes.SampleTexture2D(float2(0.375, Line), 0, Corner);
	Shapes.SampleTexture2D(float2(0.625, Line), 0, Lit);
	Lit.rgb *= Lit.a;
	Lift = Corner.z * length(AxisY);
	Sits.xy = Corner.xy + Axes.xy * Home01.x + Axes.zw * Home01.y;
}

// The air: slow, wide turns that neighbors share, so they fly as a swarm.
float3 Q = At * 0.018 + float3(0.31, 0.17, 0.23) * Time;
float3 Air = float3(sin(Q.z) + cos(Q.y), sin(Q.x) + cos(Q.z), sin(Q.y) + cos(Q.x));
float3 Q2 = At * 0.061 - float3(0.4, 0.7, 0.5) * Time + Own * 1.5;
Air += 0.5 * float3(sin(Q2.y) + cos(Q2.z), sin(Q2.z) + cos(Q2.x), sin(Q2.x) + cos(Q2.y));

float3 Want;
float Turn = 3;
float Settled = 0;
if (Seated)
{
	// Hovers at its home, a wing's width around it.
	float3 Sway = float3(sin(Time * 2.3 * Beat + Phase), sin(Time * 1.9 * Beat + Phase * 1.7), sin(Time * 1.3 * Beat + Phase * 2.9));
	float3 Home = Origin + (Sits.x - 0.5) * AxisX + (0.5 - Sits.y) * AxisY + Out * (Lift + (Own.z - 0.5) * 3) + Sway * 0.17;
	// Wind goes through the letters as it does through the grass.
	float Gust = saturate(Restless - 0.85) * 2.6;
	float Wave = Time * 3.1 - Sits.x * 9 + Sits.y * 2;
	Home += (Out * sin(Wave) + AxisY / length(AxisY) * 0.4 * sin(Wave * 1.3 + 1) + AxisX / length(AxisX) * 0.35 * sin(Wave * 0.8)) * Gust;
	float3 To = Home - At;
	float Far = length(To);
	float3 Way = To / max(Far, 0.001);
	float Travel = saturate((Far - 1.5) / 28);
	float Speed = min(Far * 5.5, 210 * Pace + Far * 0.55);
	Want = Way * Speed + Air * min(62, Speed * 0.17) * Travel + cross(Out, Way) * Speed * 0.55 * Travel;
	// It swings out from the page on its way, so crossing the page doesn't smear it.
	Want += Out * 46 * Travel * (0.3 + Own.x);
	Turn = lerp(16, 3.2 * Pace, Travel);
	Settled = 1 - smoothstep(0.8, 9, Far);
}
else if (Lead)
{
	float3 To = Pointer.xyz + Out * 7 + Air * 1.2 - At;
	Want = Pointer.w > 0 ? To * 9 : (Meadow - At) * 0.15 + Air * 24;
	Turn = Pointer.w > 0 ? 14 : 2;
}
else
{
	// Out in the meadow, or idling around the page while it looks for a place.
	bool Near = Called && (!Roams || Own.x < 0.12);
	float3 Middle = Near ? Origin + Out * 20 : Meadow;
	float3 Half = Near ? abs(Out) * 90 + abs(AxisX) * 0.62 + abs(AxisY) * 0.6 : MeadowSize * 0.5;
	float3 Off = (At - Middle) / Half;
	float3 Back = -Off * saturate(abs(Off) - 0.75) * 260;
	Want = Air * (Near ? 34 : 22) * Pace + (Own - 0.5) * 40 + Back;
	Turn = 2;
}

// A pointer stirs them, and a press goes through them as a ring.
float3 From = At - Pointer.xyz;
float Close = length(From);
if (Pointer.w > 0 && !Lead)
{
	float Stir = exp(-Close * Close / 60) * Pointer.w;
	Want += (cross(Out, From) * 9 + Out * 26) * Stir;
	Settled *= 1 - 0.5 * Stir;
}
float3 Blown = At - Pulse.xyz;
float Span = length(Blown);
float Ring = Pulse.w * 260;
float Hit = Pulse.w < 1.1 ? exp(-pow((Span - Ring) / 13, 2)) * (1 - Pulse.w / 1.1) : 0;
V += (Blown / max(Span, 1) * 0.55 + Out * (0.4 + 0.6 * Own.y)) * Hit * 2600 * Step;

V = lerp(Want, V, exp(-Turn * Step));
At += V * Step;
// Nobody flies under the grass.
At.z = max(At.z, 6 + Own.x * 8);

// Its light: the page's color once it's there, its own yellow-green before, with the slow pulse a firefly has.
float3 Paint = pow(saturate(Lit.rgb), 2.2);
float Pulsing = pow(0.5 + 0.5 * sin(Time * 1.7 * Beat + Phase), 3);
float3 Wild = lerp(float3(0.62, 1, 0.12), float3(1, 0.78, 0.16), Own.y) * (0.06 + 0.94 * Pulsing);
float Shimmer = 0.88 + 0.12 * sin(Time * 5 * Beat + Phase);
float Flash = 1 + Hit * 2.5;
float3 Shine = lerp(Wild * (Seated ? 0.55 : 1.3), Paint * Shimmer, Settled) * Glow * Flash;
if (Lead)
{
	Shine = float3(1, 0.86, 0.35) * Glow * 2.2 * saturate(Pointer.w + 0.2);
}

float Rate = length(V);
float Heading = degrees(atan2(dot(V, AxisX) / length(AxisX), dot(V, AxisY) / length(AxisY)));
float Rests = (Own.z - 0.5) * 130;
float Moves = smoothstep(4, 30, Rate);

OutPosition = At;
OutVelocity = V;
OutPerch = float4(Sits.xy, 0, Settled);
OutColor = float4(Shine, 1);
OutSize = (Size * Big * (Lead ? 2.6 : lerp(1, 0.86, Settled))).xx;
OutTurn = lerp(Rests, Heading, Moves);
OutLook = float4(Phase, Settled, Moves, Lead ? 1 : 0);
