// Boat Attack's race on a Ruin page (race.html): the place, laps and time, the order of the boats, a map drawn from the
// level's own waypoints, a speedometer, and a name over each rival. It reads the game's RaceManager and changes none
// of its scripts; the game's own race UI is hidden while the page is up.

using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Text;
using BoatAttack;
using Ruin.Unity;
using UnityEngine;

[DefaultExecutionOrder(1000)]
public sealed class RaceHud : MonoBehaviour
{
    const float MapSize = 220, MapMargin = 16, TopSpeed = 140;
    static readonly CultureInfo Plain = CultureInfo.InvariantCulture;

    RuinOverlay overlay;
    readonly Dictionary<string, ulong> elements = new();
    readonly Dictionary<string, string> shown = new();
    RaceManager.Race race;
    Vector2 mapMiddle;
    float mapScale, speed, sinceSetup;
    int counted, calls, place;

    [RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.AfterSceneLoad)]
    static void Bootstrap()
    {
        var hud = new GameObject("Ruin race HUD");
        DontDestroyOnLoad(hud);
        var overlay = hud.AddComponent<RuinOverlay>();
        overlay.page = "Ruin/race.html";
        overlay.gamepad = false;
        hud.AddComponent<RaceHud>().overlay = overlay;
    }

    void LateUpdate()
    {
        if (overlay.Document == null)
        {
            return;
        }
        var data = RaceManager.RaceData;
        var ready = data?.boats is { Count: > 0 } boats && boats.All(b => b.Boat) && WaypointGroup.Instance;
        overlay.enabled = ready;
        // The page is made for a screen 720 pixels high.
        overlay.scale = Screen.height / 720f;
        if (!ready)
        {
            race = null;
            return;
        }
        if (race != data)
        {
            race = data;
            NewRace();
        }
        if (race.boats[0].Boat.RaceUi is { } old && old.TryGetComponent<Canvas>(out var canvas))
        {
            canvas.enabled = false;
        }
        Countdown();
        Boats();
        Clock();
        Speed();
    }

    void NewRace()
    {
        place = 0;
        counted = 4;
        sinceSetup = 0;
        Text("laps", race.laps.ToString());
        for (var i = 0; i < race.boats.Count; i++)
        {
            var boat = race.boats[i];
            var hull = ColorUtility.ToHtmlStringRGB(boat.livery.primaryColor);
            Text($"name-{i}", i == 0 ? "You" : boat.boatName);
            Style($"hull-{i}", $"background: #{hull}");
            if (i > 0)
            {
                Text($"tag-name-{i}", boat.boatName);
            }
        }

        var points = WaypointGroup.Instance.WPs.Select(w => new Vector2(w.point.x, w.point.z)).ToArray();
        var least = points.Aggregate(Vector2.Min);
        var most = points.Aggregate(Vector2.Max);
        mapMiddle = (least + most) / 2;
        mapScale = (MapSize - MapMargin * 2) / Mathf.Max(most.x - least.x, most.y - least.y);
        // A smooth line through the waypoints: a curve around each, from the middle of one side to the next's.
        var path = new StringBuilder();
        for (var i = 0; i < points.Length; i++)
        {
            var at = OnMap(points[i]);
            var next = OnMap(points[(i + 1) % points.Length]);
            if (i == 0)
            {
                path.Append("M").Append(Pair((OnMap(points[^1]) + at) / 2));
            }
            path.Append(" Q").Append(Pair(at)).Append(" ").Append(Pair((at + next) / 2));
        }
        Attribute("track", "d", path + " Z");
        Attribute("track-edge", "d", path + " Z");
    }

    Vector2 OnMap(Vector2 at)
    {
        var from = (at - mapMiddle) * mapScale;
        return new Vector2(MapSize / 2 + from.x, MapSize / 2 - from.y);
    }

    /// The game waits three seconds once its opening shots are over.
    void Countdown()
    {
        if (RaceManager.RaceStarted)
        {
            if (counted > 0)
            {
                counted = 0;
                Again("count", 0, "Go!");
            }
            return;
        }
        var opening = GameObject.FindWithTag("introCameras");
        if (opening && opening.activeInHierarchy)
        {
            sinceSetup = 0;
            counted = 4;
            return;
        }
        sinceSetup += Time.deltaTime;
        var left = Mathf.Clamp(Mathf.CeilToInt(3 - sinceSetup), 1, 3);
        if (left < counted)
        {
            counted = left;
            Again("count", left, left.ToString());
        }
    }

    void Boats()
    {
        var camera = Camera.main;
        var me = race.boats[0].Boat;
        float Along(Boat b) => (b.LapCount + b.LapPercentage) * WaypointGroup.Instance.length;
        // The game sorts them once they move: until then they're in the order of the grid.
        var moving = RaceManager.RaceStarted && RaceManager.RaceTime > 0.5f;
        var order = race.boats.Select((b, i) => (b.Boat, i)).OrderBy(b => moving ? b.Boat.Place : b.i).ToArray();
        for (var row = 0; row < order.Length; row++)
        {
            var (boat, i) = order[row];
            // The shorter way round: the grid is behind the line, which some have crossed before others.
            var length = WaypointGroup.Instance.length;
            var gap = Mathf.Repeat(Along(boat) - Along(me) + length / 2, length) - length / 2;
            var gapText = i == 0 || !moving ? "" : $"{(gap < 0 ? "−" : "+")}{Mathf.Abs(gap):0} m";
            Text($"row-place-{i}", (row + 1).ToString());
            Style($"row-{i}", Move(0, row * 44));
            Text($"gap-{i}", gapText);
            var at = boat.transform.position;
            var dot = OnMap(new Vector2(at.x, at.z));
            Style($"boat-{i}", Move(dot.x, dot.y));
            if (i == 0)
            {
                continue;
            }
            var on = camera ? camera.WorldToScreenPoint(at + Vector3.up * 3.2f) : Vector3.back;
            var seen = on.z is > 4 and < 160;
            Class($"tag-{i}", "on", seen);
            if (seen)
            {
                Style($"tag-{i}", Move(on.x / overlay.scale, (Screen.height - on.y) / overlay.scale));
                Text($"tag-place-{i}", (row + 1).ToString());
                Text($"tag-gap-{i}", $"{on.z:0} m");
            }
        }

        var now = Array.FindIndex(order, b => b.i == 0) + 1;
        if (now == place)
        {
            return;
        }
        if (moving && place > 0)
        {
            Again("call", ++calls, now < place ? $"Up to {now}{Nth(now)}!" : $"Down to {now}{Nth(now)}");
        }
        place = now;
        Text("place", place.ToString());
        Text("nth", Nth(place));
    }

    static string Nth(int place) => place switch { 1 => "st", 2 => "nd", 3 => "rd", _ => "th" };

    void Clock()
    {
        var time = TimeSpan.FromSeconds(RaceManager.RaceTime);
        Text("time", $"{time.Minutes}:{time.Seconds:00}.{time.Milliseconds / 100}");
        Text("lap", Mathf.Clamp(race.boats[0].Boat.LapCount, 1, race.laps).ToString());
    }

    void Speed()
    {
        var now = race.boats[0].Boat.engine.RB.linearVelocity.magnitude * 3.6f;
        speed = Mathf.Lerp(speed, now, 1 - Mathf.Exp(-8 * Time.deltaTime));
        var part = Mathf.Clamp01(speed / TopSpeed);
        Text("speed", Mathf.RoundToInt(speed).ToString());
        Style("arc", string.Format(Plain, "stroke-dashoffset: {0:0.0}", 100 - part * 100));
        Style("needle", string.Format(Plain, "transform: rotate({0:0.0}deg)", part * 270 - 135));
        Class("arc", "fast", part > 0.8f);
    }

    static string Pair(Vector2 at) => string.Format(Plain, "{0:0.0} {1:0.0}", at.x, at.y);
    static string Move(float x, float y) => string.Format(Plain, "transform: translate({0:0.0}px, {1:0.0}px)", x, y);

    ulong Element(string id)
    {
        if (!elements.TryGetValue(id, out var node))
        {
            elements[id] = node = overlay.Document.Element(id);
        }
        return node;
    }

    /// Whether this is news to the page: what it already shows isn't sent again.
    bool News(string what, string value)
    {
        if (shown.TryGetValue(what, out var last) && last == value)
        {
            return false;
        }
        shown[what] = value;
        return true;
    }

    void Text(string id, string text)
    {
        if (News(id, text))
        {
            overlay.Document.SetText(Element(id), text);
        }
    }

    void Attribute(string id, string name, string value)
    {
        if (News(id + "@" + name, value))
        {
            overlay.Document.SetAttribute(Element(id), name, value);
        }
    }

    void Style(string id, string style) => Attribute(id, "style", style);

    void Class(string id, string name, bool on)
    {
        if (News(id + "." + name, on ? "on" : ""))
        {
            overlay.Document.SetClass(Element(id), name, on);
        }
    }

    /// Plays an animation again: two elements have it, and take turns.
    void Again(string id, int turn, string text)
    {
        Class($"{id}-{(turn + 1) % 2}", "go", false);
        Text($"{id}-{turn % 2}", text);
        Class($"{id}-{turn % 2}", "go", true);
    }
}
