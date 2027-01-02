#include "Wickfall.h"

#include "Core/CommandLine/CommandLine.h"
#include "Core/Engine/Engine.h"
#include "Core/Math/Random.h"
#include "World/Entity/Components/CameraComponent.h"
#include "World/Subsystems/CameraSubsystem.h"
#include "World/Subsystems/InputSubsystem.h"
#include "World/World.h"

#include <algorithm>
#include <cmath>
#include <cstdio>

namespace Lumina
{
    namespace
    {
        constexpr float kDegrees = 57.29578f;
        constexpr float kNightSeconds = 150.0f;
        constexpr int32 kGunHolds = 6;
        constexpr int32 kMostSpare = 24;
        constexpr float kReloadSeconds = 1.5f;
        // Where wisps come from, and how much of the fire each takes, in percent.
        constexpr float kFarAway = 27.0f;
        constexpr float kChill = 13.0f;
        // How much of the compass's 120 degrees is to each side.
        constexpr float kCompassSide = 60.0f;

        float Between(float Low, float High)
        {
            return Math::RandRange(Low, High);
        }

        // An angle from -180 to 180 degrees.
        float Turned(float Degrees)
        {
            return Degrees - 360.0f * std::floor((Degrees + 180.0f) / 360.0f);
        }
    }

    bool CWickfall::ShouldCreate()
    {
        return !Global::GIsHeadless && Global::GCommandLine->Has("wickfall");
    }

    void CWickfall::OnWorldReady()
    {
        BuildPlace();
        ApplySettings();
        StartNight();
        Hud.Open(this, "Source/wickfall-hud.html");
        Menu.OnBack = [this]
        {
            if (bSettings)
            {
                CloseSettings();
            }
            else if (!bOver)
            {
                Resume();
            }
        };
    }

    void CWickfall::OnUpdate(float DeltaTime)
    {
        if (Menu.IsOpen())
        {
            return;
        }
        // The key that closed the menu is still new in the frame it did.
        CInputSubsystem* Input = GetWorld()->GetInput();
        if (!std::exchange(bJustResumed, false) &&
            (Input->WasKeyPressed(EKey::Escape) || Input->WasGamepadButtonPressed(EGamepadButton::Start)))
        {
            OpenMenu();
            return;
        }
        const float Step = std::min(DeltaTime, 0.05f);
        Seconds += Step;
        Look(Step);
        Walk(Step);
        UseGun(Step);
        MoveWisps(Step);
        BurnFire(Step);
        MovePlace(Step);
        MoveView();
        ShowOnScreen(Step);
    }

    //~ The menu.

    void CWickfall::OpenMenu()
    {
        GetWorld()->SetPaused(true);
        bPaused = true;
        bSettings = false;
        Menu.Open(this, "Source/wickfall-menu.html", RuinLumina::ERuinPage::Menu);
        Menu.Focus(bOver ? "again" : "resume");
    }

    void CWickfall::Resume()
    {
        Menu.Close();
        GetWorld()->SetPaused(false);
        bPaused = false;
        bJustResumed = true;
    }

    void CWickfall::PlayAgain()
    {
        StartNight();
        Resume();
    }

    void CWickfall::OpenSettings()
    {
        bSettings = true;
        Menu.Focus("field-of-view");
    }

    void CWickfall::CloseSettings()
    {
        bSettings = false;
        Menu.Focus("settings");
    }

    void CWickfall::Quit()
    {
        Global::GEngine->RequestExitGame();
    }

    void CWickfall::SetAim(FString Color)
    {
        Aim = Color;
    }

    void CWickfall::ApplySettings()
    {
        SCameraComponent& Lens = GetWorld()->GetComponent<SCameraComponent>(Camera);
        Lens.SetFOV(FieldOfView);
        Lens.PostProcess.ExposureCompensation = (Brightness - 50.0f) / 25.0f;
        Lens.PostProcess.BloomIntensity = Glow * 0.0025f;
    }

    //~ The game.

    void CWickfall::StartNight()
    {
        bOver = false;
        bWon = false;
        Burning = 82.0f;
        Logs = 4;
        Loaded = kGunHolds;
        Spare = 18;
        PutOut = 0;
        Seconds = 0.0f;
        Reloading = 0.0f;
        UntilWisp = 1.5f;
        Standing = FVector3(0.0f, 1.68f, -4.6f);
        Yaw = 0.0f;
        Pitch = -2.0f;
        Hits.Reset();
        for (FWisp& Wisp : Flock)
        {
            Wisp.Health = 0;
        }
        Say("Keep the fire burning until dawn");
    }

    void CWickfall::EndNight(bool bFireLasted)
    {
        bOver = true;
        bWon = bFireLasted;
        OpenMenu();
    }

    void CWickfall::Look(float DeltaTime)
    {
        CInputSubsystem* Input = GetWorld()->GetInput();
        const float Speed = 0.3f + LookSpeed * 0.014f;
        const FVector2 Mouse = Input->GetMouseDelta() * (0.09f * Speed);
        // The stick turns slowly near its middle, for aiming, and fast at its edge.
        const FVector2 Stick = Input->GetGamepadRightStick();
        const float Far = std::sqrt(Stick.x * Stick.x + Stick.y * Stick.y);
        const FVector2 Turn = Stick * (Far * 170.0f * Speed * DeltaTime);
        const float Up = (Turn.y * 0.7f - Mouse.y) * (bInvertLook ? -1.0f : 1.0f);
        Yaw = Turned(Yaw + Turn.x + Mouse.x);
        Pitch = std::clamp(Pitch + Up, -70.0f, 75.0f);
    }

    void CWickfall::Walk(float DeltaTime)
    {
        CInputSubsystem* Input = GetWorld()->GetInput();
        auto Axis = [Input](EKey Plus, EKey Minus)
        {
            return float(Input->IsKeyDown(Plus)) - float(Input->IsKeyDown(Minus));
        };
        FVector2 Go = Input->GetGamepadLeftStick() + FVector2(Axis(EKey::D, EKey::A), Axis(EKey::W, EKey::S));
        const float Far = std::sqrt(Go.x * Go.x + Go.y * Go.y);
        if (Far > 1.0f)
        {
            Go = Go / Far;
        }
        const float East = std::sin(Yaw / kDegrees);
        const float North = std::cos(Yaw / kDegrees);
        const FVector3 Step = FVector3(East * Go.y + North * Go.x, 0.0f, North * Go.y - East * Go.x) * (3.6f * DeltaTime);
        FVector3 To = Standing + Step;
        // Out of the fire, and inside the ring of stones.
        const float Out = std::sqrt(To.x * To.x + To.z * To.z);
        const float Held = std::clamp(Out, 1.5f, 7.4f);
        if (Out > 0.001f)
        {
            To.x *= Held / Out;
            To.z *= Held / Out;
        }
        Standing = To;
    }

    void CWickfall::UseGun(float DeltaTime)
    {
        CInputSubsystem* Input = GetWorld()->GetInput();
        UntilShot -= DeltaTime;
        Kick = std::max(Kick - DeltaTime * 5.0f, 0.0f);
        Flash = std::max(Flash - DeltaTime * 9.0f, 0.0f);
        const bool bReload = Input->WasKeyPressed(EKey::R) || Input->WasGamepadButtonPressed(EGamepadButton::FaceLeft);
        const bool bShoot = Input->WasMouseButtonPressed(EMouseKey::ButtonLeft) ||
                            Input->WasGamepadButtonPressed(EGamepadButton::RightTrigger);
        if (Reloading > 0.0f)
        {
            Reloading += DeltaTime / kReloadSeconds;
            if (Reloading >= 1.0f)
            {
                const int32 Taken = std::min(kGunHolds - Loaded, Spare);
                Loaded += Taken;
                Spare -= Taken;
                Reloading = 0.0f;
            }
        }
        else if ((bReload || (bShoot && Loaded == 0)) && Loaded < kGunHolds && Spare > 0)
        {
            Reloading = 0.001f;
        }
        else if (bShoot && Loaded > 0 && UntilShot <= 0.0f)
        {
            Shoot();
        }
    }

    void CWickfall::Shoot()
    {
        --Loaded;
        UntilShot = 0.22f;
        Kick = 1.0f;
        Flash = 1.0f;
        const FVector3 Along = LookingAlong();

        // The nearest wisp the flare passes through, a little wider than it looks.
        FWisp* Struck = nullptr;
        float Reach = 60.0f;
        float Beside = 0.0f;
        for (FWisp& Wisp : Flock)
        {
            const FVector3 To = Wisp.Place - Standing;
            const float Ahead = Math::Dot(To, Along);
            const float Off = Math::Length(To - Along * Ahead);
            if (Wisp.Health > 0 && Ahead > 0.0f && Ahead < Reach && Off < Wisp.Size * 0.5f + 0.18f)
            {
                Struck = &Wisp;
                Reach = Ahead;
                Beside = Off;
            }
        }
        FFlare& Flare = Flares[NextFlare];
        NextFlare = (NextFlare + 1) % Flares.Num();
        Flare.From = Standing + Along * 0.9f;
        Flare.Going = Along;
        Flare.Gone = 0.0f;
        Flare.Reach = Reach - 0.9f;
        if (Struck == nullptr)
        {
            return;
        }

        SHitNumber Hit;
        Hit.bHeart = Beside < Struck->Size * 0.22f;
        Hit.Amount = int32(Between(31.0f, 40.0f) * (Hit.bHeart ? 2.0f : 1.0f));
        Hit.Place = Struck->Place + FVector3(Between(-0.2f, 0.2f), Struck->Size * 0.6f, 0.0f);
        Hits.Add(Hit);
        HitMark = 1.0f;
        Struck->Health -= Hit.Amount;
        Struck->Away += 0.5f;
        if (Struck->Health <= 0)
        {
            ++PutOut;
            Spare = std::min(Spare + 2, kMostSpare);
            Burst(Struck->Place, true, 22, 4.5f);
        }
        else
        {
            Burst(Struck->Place, true, 6, 2.5f);
        }
    }

    void CWickfall::SendWisp()
    {
        for (FWisp& Wisp : Flock)
        {
            if (Wisp.Health > 0)
            {
                continue;
            }
            const bool bLarge = Night > 0.25f && Between(0.0f, 1.0f) < 0.3f;
            Wisp.Health = bLarge ? 110 : 60;
            Wisp.Size = bLarge ? 0.62f : 0.40f;
            Wisp.Speed = Between(1.5f, 2.2f) * (bLarge ? 0.8f : 1.0f) + Night;
            Wisp.Around = Between(0.0f, 360.0f);
            // Now and then where the player looks, so that there's something to see.
            if (Between(0.0f, 1.0f) < 0.55f)
            {
                Wisp.Around = Yaw + Between(-38.0f, 38.0f);
            }
            Wisp.Away = kFarAway;
            Wisp.Sway = Between(0.0f, 6.28f);
            Wisp.Place = FVector3(std::sin(Wisp.Around / kDegrees), 0.05f, std::cos(Wisp.Around / kDegrees)) * kFarAway;
            for (FVector3& Trailing : Wisp.Trailing)
            {
                Trailing = Wisp.Place;
            }
            return;
        }
    }

    void CWickfall::MoveWisps(float DeltaTime)
    {
        UntilWisp -= DeltaTime;
        if (UntilWisp <= 0.0f)
        {
            SendWisp();
            UntilWisp = Between(2.6f, 4.2f) - 1.6f * Night;
        }
        for (FWisp& Wisp : Flock)
        {
            if (Wisp.Health <= 0)
            {
                continue;
            }
            Wisp.Away -= Wisp.Speed * DeltaTime;
            if (Wisp.Away < 0.5f)
            {
                Wisp.Health = 0;
                Burning -= kChill;
                Burst(kFire, true, 18, 3.5f);
                Say("A wisp reached the fire");
                continue;
            }
            // Around stones it doesn't know of, from side to side, and up as it nears the flame.
            const float Swing = float(std::sin(Seconds * 0.9f + Wisp.Sway)) * std::min(Wisp.Away * 1.2f, 14.0f);
            const float At = (Wisp.Around + Swing) / kDegrees;
            const float Close = 1.0f - Wisp.Away / kFarAway;
            const float High = 1.15f + 0.9f * (1.0f - Close) + 0.28f * float(std::sin(Seconds * 1.7f + Wisp.Sway * 2.0f));
            Wisp.Place = FVector3(std::sin(At) * Wisp.Away, High, std::cos(At) * Wisp.Away);
        }
    }

    void CWickfall::BurnFire(float DeltaTime)
    {
        CInputSubsystem* Input = GetWorld()->GetInput();
        const FVector3 To = kFire - Standing;
        const float Away = std::sqrt(To.x * To.x + To.z * To.z);
        const float Facing = Math::Dot(Math::Normalize(To), LookingAlong());
        bCanFeed = Logs > 0 && Away < 3.4f && Facing > 0.55f && Burning < 72.0f;
        if (bCanFeed && (Input->WasKeyPressed(EKey::E) || Input->WasGamepadButtonPressed(EGamepadButton::FaceTop)))
        {
            --Logs;
            Burning = std::min(Burning + 28.0f, 100.0f);
            bCanFeed = false;
            Burst(kFire, false, 26, 2.8f);
            Say("The fire takes the log");
        }

        Burning -= 0.75f * DeltaTime;
        Fire = std::max(int32(std::ceil(Burning)), 0);
        Night = std::min(Seconds / kNightSeconds, 1.0f);
        if (Burning <= 0.0f || Night >= 1.0f)
        {
            EndNight(Burning > 0.0f);
        }
    }

    //~ What the HUD shows of it.

    FString CWickfall::Dawn() const
    {
        const int Left = int(std::ceil((1.0f - Night) * kNightSeconds));
        char Text[16];
        std::snprintf(Text, sizeof(Text), "%d:%02d", Left / 60, Left % 60);
        return FString(Text);
    }

    void CWickfall::Say(const char* What)
    {
        News = What;
        NewsLeft = 3.2f;
    }

    // In percent of the screen, or off it when it's behind the player.
    FVector2 CWickfall::OnScreen(const FVector3& Place) const
    {
        CCameraSubsystem* View = GetWorld()->GetCamera();
        const SScreenProjection At = View->WorldToScreen(Place);
        const FVector2 Size = View->GetViewportSize();
        if (!At.bOnScreen || Size.x <= 0.0f || Size.y <= 0.0f)
        {
            return FVector2(-100.0f, -100.0f);
        }
        return FVector2(At.Position.x / Size.x * 100.0f, At.Position.y / Size.y * 100.0f);
    }

    void CWickfall::ShowOnScreen(float DeltaTime)
    {
        Heading = Yaw < 0.0f ? Yaw + 360.0f : Yaw;
        HitMark = std::max(HitMark - DeltaTime * 3.5f, 0.0f);
        Spread = Kick;
        NewsLeft -= DeltaTime;
        if (NewsLeft <= 0.0f)
        {
            News = "";
        }

        Wisps.Reset();
        for (const FWisp& Wisp : Flock)
        {
            if (Wisp.Health <= 0)
            {
                continue;
            }
            const FVector3 To = Wisp.Place - Standing;
            const float Side = Turned(float(std::atan2(To.x, To.z)) * kDegrees - Yaw);
            SWispMark Mark;
            Mark.bPast = std::abs(Side) > kCompassSide;
            Mark.Across = 50.0f + 50.0f * std::clamp(Side / kCompassSide, -1.0f, 1.0f);
            Mark.Near = std::clamp(1.0f - Wisp.Away / kFarAway, 0.0f, 1.0f);
            Wisps.Add(Mark);
        }

        for (int32 I = Hits.Num() - 1; I >= 0; --I)
        {
            SHitNumber& Hit = Hits[I];
            Hit.Age += DeltaTime;
            if (Hit.Age > 0.9f)
            {
                Hits.RemoveAt(I);
                continue;
            }
            const FVector2 At = OnScreen(Hit.Place + FVector3(0.0f, Hit.Age * 0.7f, 0.0f));
            Hit.Across = At.x;
            Hit.Down = At.y;
            Hit.Strength = std::min((0.9f - Hit.Age) * 3.0f, 1.0f);
        }

        const FVector2 At = OnScreen(kFire - FVector3(0.0f, 0.55f, 0.0f));
        FireAcross = At.x;
        FireDown = std::min(At.y, 80.0f);
    }
}
