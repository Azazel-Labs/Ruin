#pragma once

// A page over the game's screen, whose values and handlers are those of the object that opens it (RuinByName.h):
//
//     void OnWorldReady() override { Page.Open(this, "Source/shop.html"); }
//     RuinLumina::FRuinPage Page;
//
// That's all: the page reads the object each frame, is drawn over the world's finished picture, and closes with the
// object. As a menu it also has the mouse, the keyboard and the gamepad: `Page.Open(this, "Source/shop.html", ERuinPage::Menu)`.
// Several pages share the player's input: the one that's opened last is in front.
// Its pictures of buttons, `<img src="pad:south">`, are those of what the player uses, in a HUD too.
// Saving the page's file shows at once.

#include "RuinBackend.h"
#include "RuinByName.h"

#include "Core/Delegates/CoreDelegates.h"
#include "Core/Engine/Engine.h"
#include "Core/Windows/Window.h"
#include "Core/Windows/WindowInput.h"
#include "Input/Gamepad.h"
#include "Input/InputViewport.h"
#include "Log/Log.h"
#include "World/Scene/RenderScene/RenderCallbacks.h"
#include "World/Subsystems/InputSubsystem.h"
#include "World/World.h"

#include <algorithm>
#include <chrono>
#include <filesystem>
#include <functional>
#include <memory>
#include <string>
#include <utility>
#include <vector>

namespace RuinLumina
{
    enum class ERuinPage : uint8
    {
        // Shown over the game, which keeps the mouse and the keyboard. While the cursor shows, the mouse is the page's where it
        // shows something. A button with an `accesskey` is pressed with its key and its gamepad button, unless a menu is open.
        Hud,
        // Shows the cursor, and has the mouse, the keyboard and the gamepad while it's open. The game reads them still, as with
        // Lumina's own menus: pause it, or push a layer of actions that blocks its own.
        Menu,
        // As a Hud, but the mouse is as much that of the pages behind it, and of the game: for one that only watches.
        Watch,
    };

    class FRuinPage
    {
    public:
        // What Escape, B and Start do in a menu, when nothing on the page had a use for them: go back, or close it. It's called
        // when it's safe to, also while the world is paused.
        std::function<void()> OnBack;

        FRuinPage() = default;
        ~FRuinPage() { Close(); }
        LE_NO_COPYMOVE(FRuinPage);

        // Shows the page of an object that has a world: a subsystem's or a script's own, usually `this`. The path is from the
        // project's folder. False, and an error in the log, when there's no such page; false too on a server without a
        // screen. Call it on the game's thread.
        template <typename T>
        bool Open(T* Owner, const char* Path, ERuinPage Kind = ERuinPage::Hud)
        {
            return Open(Owner->GetWorld(), Owner, Path, Kind);
        }

        bool Open(CWorld* InWorld, CObject* Owner, const char* Path, ERuinPage Kind = ERuinPage::Hud)
        {
            Close();
            // A server without a screen has no page.
            if (Global::GIsHeadless)
            {
                return false;
            }
            if (InWorld == nullptr || Owner == nullptr)
            {
                LOG_ERROR("Ruin: {} has no world to be shown in.", Path);
                return false;
            }
            const FStringView Project = Global::GEngine->GetProjectPath();
            File = std::string(Project.GetData(), size_t(Project.Len())) + "/" + Path;
            Game = Owner;
            World = InWorld;
            if (!Load())
            {
                return false;
            }
            Core = ruin_core_new(4096);
            const RuinStr Math = ruin_shader_hlsl();
            const std::string Bindings = ReadText(ShaderFolder() + "/RuinPaint.slang");
            if (Bindings.empty() || !Backend.Paint.Compile(std::string(Math.ptr, Math.len) + "\n" + Bindings, "vs", "fs", "RuinPaint", true))
            {
                LOG_ERROR("Ruin: RuinPaint.slang isn't in {}, or doesn't compile.", ShaderFolder().c_str());
                Close();
                return false;
            }
            bMenu = Kind == ERuinPage::Menu;
            Takes = bMenu ? RUIN_TAKES_EVERYWHERE : Kind == ERuinPage::Watch ? RUIN_TAKES_NOTHING : RUIN_TAKES_SHOWN;
            Check(ruin_document_set_takes(Document, Takes), "say what the page takes");
            Callback = InWorld->AddRenderCallback(ERenderStage::Overlay, [this](FRenderContext& Context) { Draw(Context); }, "Ruin");
            // After a frame's input has come, and before the game's own update.
            Pumped = FCoreDelegates::Get().OnInputPumped.AddLambda([this] { TakeInput(); });
            // Its textures go before the GPU does, if the game ends with the page open.
            Ending = FCoreDelegates::OnEngineShutdownStarted.AddLambda([this] { Close(); });
            // A button that's down already, such as the one that opened this, isn't pressed here.
            CInputSubsystem* Devices = InWorld->GetInput();
            Input.Held = Devices != nullptr ? PadButtons(*Devices) : 0;
            if (Input.Pages.empty())
            {
                Listen();
            }
            Input.Pages.push_back(this);
            return true;
        }

        void Close()
        {
            Binding.reset();
            if (Document == nullptr)
            {
                return;
            }
            CWorld* Shown = World.Get();
            if (Core != nullptr && Callback.IsValid())
            {
                if (Shown != nullptr)
                {
                    Shown->RemoveRenderCallback(Callback);
                    if (Lease != 0 && Shown->GetInput() != nullptr)
                    {
                        Shown->GetInput()->ReleaseInputMode(Lease);
                    }
                }
                Lease = 0;
                Callback = {};
                FCoreDelegates::Get().OnInputPumped.Remove(Pumped);
                FCoreDelegates::OnEngineShutdownStarted.Remove(Ending);
                std::erase(Input.Pages, this);
                if (Input.Pages.empty())
                {
                    Deafen();
                }
                Pressed = Told = 0;
            }
            RHI::WaitDeviceIdle();
            Backend.Shutdown();
            ruin_core_free(Core);
            ruin_document_free(Document);
            Core = nullptr;
            Document = nullptr;
            bBack = false;
            ToFocus.clear();
        }

        bool IsOpen() const { return Document != nullptr; }

        // Whether the mouse is on something a page shows, or anywhere while a menu is open. Lumina's input is the game's all the
        // same, so ask before you act on a click.
        static bool HasPointer()
        {
            for (const FRuinPage* Page : Input.Pages)
            {
                FVector2 At;
                if (Page->Pressed != 0 || (Page->Mouse(At) && ruin_document_covers(Page->Document, At.x, At.y)))
                {
                    return true;
                }
            }
            return false;
        }

        // Gives the focus to the element with an id, from which the arrow keys and the d-pad go on: the first of a menu, say. It
        // may be one that a `{{if …}}` is about to show.
        void Focus(const char* Id) { ToFocus = Id; }

        // The page itself, for the rest of ruin.h, or null while it's closed.
        RuinDocument* GetDocument() const { return Document; }

    private:
        // Opens the file, or opens it again after it was saved.
        bool Load()
        {
            RuinDocument* New = ruin_document_open(File);
            if (New == nullptr)
            {
                const RuinStr Why = ruin_last_error();
                LOG_ERROR("Ruin: {}: {}", File.c_str(), std::string(Why.ptr, Why.len).c_str());
                return false;
            }
            const RuinStr Problems = ruin_document_diagnostics(New);
            if (Problems.len != 0)
            {
                LOG_WARN("Ruin: {}:\n{}", File.c_str(), std::string(Problems.ptr, Problems.len).c_str());
            }
            Binding.reset();
            if (Document != nullptr)
            {
                CheckStatus(ruin_document_keep_state_from(New, Document), "keep what was typed");
                ruin_document_free(Document);
            }
            Document = New;
            Check(ruin_document_set_takes(Document, Takes), "say what the page takes");
            PlayingWith = RUIN_PAD_NONE;
            Saved = SavedAt();
            CObject* Owner = Game.Get();
            const CStruct* Class = Owner->GetClass();
            Binding = std::make_unique<ruin::ByName>(Reflection, Document, ruin::Object{ Class, Owner, true },
                                                     [](const std::string& Problem) { LOG_WARN("Ruin: {}", Problem.c_str()); });
            return true;
        }

        std::filesystem::file_time_type SavedAt() const
        {
            std::error_code None;
            return std::filesystem::last_write_time(std::filesystem::u8path(File), None);
        }

        // The game's handlers run here. One may close this page, or destroy what has it.
        void TakeInput()
        {
            if (Game.Get() == nullptr || World.Get() == nullptr)
            {
                Close();
                return;
            }
            const auto Now = std::chrono::steady_clock::now();
            if (Now - Looked > std::chrono::milliseconds(250))
            {
                Looked = Now;
                // A file that's being written may not be there for a moment.
                const std::filesystem::file_time_type At = SavedAt();
                if (At != Saved && At != (std::filesystem::file_time_type::min)())
                {
                    Saved = At;
                    Load();
                }
            }
            CInputSubsystem* Devices = World.Get()->GetInput();
            if (bMenu && Lease == 0)
            {
                Lease = Devices->AcquireInputMode(EInputMode::GameAndUI, EMouseMode::Normal);
            }
            // The first page of a frame does this for all of them: there's nothing new for the next.
            TakePad(*Devices);
            if (Keyboard() == this)
            {
                TakeSticks(*Devices);
            }
            FollowDevice(*Devices);
            // Nothing of this object may be used after it says no.
            if (Binding->take_events() && std::exchange(bBack, false) && OnBack)
            {
                // A copy, as it may destroy this.
                const std::function<void()> Back = OnBack;
                Back();
            }
        }

        // The page's pictures of buttons are of the gamepad while the player uses it, and else of keys and the mouse.
        void FollowDevice(CInputSubsystem& Devices)
        {
            uint32 Now = RUIN_PAD_NONE;
            if (Devices.IsGamepadConnected() && Devices.GetLastUsedDevice() == EInputDevice::Gamepad)
            {
                switch (FInputViewportRegistry::Get().GetGamepads().GetCombined().Family)
                {
                case EGamepadFamily::Xbox:        Now = RUIN_PAD_XBOX; break;
                case EGamepadFamily::PlayStation: Now = RUIN_PAD_PLAYSTATION; break;
                case EGamepadFamily::Switch:      Now = RUIN_PAD_SWITCH; break;
                default:                          Now = RUIN_PAD_GENERIC; break;
                }
            }
            if (Now != PlayingWith)
            {
                PlayingWith = Now;
                if (Now != RUIN_PAD_NONE)
                {
                    Check(ruin_document_set_pad(Document, 1, Now), "say which gamepad there is");
                }
                Check(ruin_document_set_playing_with(Document, 1, Now), "say what's played with");
            }
        }

        void Draw(FRenderContext& Context)
        {
            const FRenderTexture& Screen = Context.SceneColor;
            if (Binding == nullptr || Game.Get() == nullptr || !Screen.IsValid())
            {
                return;
            }
            Binding->flush();
            if (!ToFocus.empty())
            {
                const RuinNode Node = ruin_document_element(Document, ToFocus);
                if (Node == RUIN_NO_NODE)
                {
                    LOG_WARN("Ruin: {} has no element with the id {} to focus.", File.c_str(), ToFocus.c_str());
                }
                else
                {
                    ruin_document_focus(Document, 1, Node);
                }
                ToFocus.clear();
            }
            const std::chrono::duration<double> Time = std::chrono::steady_clock::now() - Start;
            Check(ruin_document_set_time(Document, Time.count()), "set the time");
            Check(ruin_document_follow_user_settings(Document), "follow the user's settings");
            FWindow* Window = Windowing::TryGetPrimaryWindowHandle();
            const float Density = Window != nullptr ? std::max(Window->GetContentScale(), 1.0f) : 1.0f;
            Check(ruin_document_update(Document, Screen.Extent.x, Screen.Extent.y, Density) != RUIN_DAMAGE_ERROR, "update the page");
            CheckStatus(ruin_core_update(Core, Document), "read the page");
            Backend.Upload(Context.CmdList, Core);
            Backend.Draw(Context.CmdList, Core, Document, Screen.Texture, Screen.Format, Screen.Extent.x, Screen.Extent.y, true, nullptr,
                         nullptr);
        }

        // What the player does, for all the pages there are, as the window hears of it: the one in front has it first. No code of
        // the game's runs here, so the list stays as it is.
        static void Listen()
        {
            FWindow* Window = Windowing::TryGetPrimaryWindowHandle();
            if (Window == nullptr)
            {
                return;
            }
            Input.Handles[0] = Window->OnMouseMove.AddLambda([](FWindow*, const FMouseMoveInput&) { Move(); });
            Input.Handles[1] = Window->OnMouseButton.AddLambda([](FWindow*, const FMouseButtonInput& In)
            {
                const int Index = int(In.Button);
                if (Index <= 2)
                {
                    Press(Index == 1 ? RUIN_BUTTON_SECONDARY : Index == 2 ? RUIN_BUTTON_MIDDLE : RUIN_BUTTON_PRIMARY, In.bPressed);
                }
            });
            Input.Handles[2] = Window->OnScroll.AddLambda([](FWindow*, const FMouseScrollInput& In)
            {
                // A notch up is positive here and scrolls up, and Ruin's dy is a browser's deltaY.
                Front([&](FRuinPage& Page)
                {
                    FVector2 At;
                    return Page.Mouse(At) && ruin_document_wheel_lines(Page.Document, 0.0f, -In.Delta).taken;
                });
            });
            Input.Handles[3] = Window->OnChar.AddLambda([](FWindow*, uint32 Letter)
            {
                if (const FRuinPage* Page = Keyboard())
                {
                    char Text[4];
                    ruin_document_text(Page->Document, {Text, Utf8(Letter, Text)});
                }
            });
            Input.Handles[4] = Window->OnKey.AddLambda([](FWindow*, const FKeyInput& In)
            {
                // Lumina's key codes are GLFW's. What a key types comes through OnChar.
                const RuinStr Name = ruin_key_name_glfw(int32_t(In.Key));
                if (Name.len == 0)
                {
                    return;
                }
                const uint32 Mods = (In.bShift ? RUIN_MOD_SHIFT : 0u) | (In.bCtrl ? RUIN_MOD_CTRL : 0u) |
                                    (In.bAlt ? RUIN_MOD_ALT : 0u) | (In.bSuper ? RUIN_MOD_META : 0u);
                FRuinPage* First = Keyboard();
                if (First != nullptr)
                {
                    const RuinResponse Did = ruin_document_key(First->Document, Name, "", !In.bPressed ? RUIN_PRESS_UP : In.bRepeat ? RUIN_PRESS_HELD : RUIN_PRESS_DOWN, Mods);
                    First->bBack |= First->bMenu && In.Key == EKey::Escape && In.bPressed && !In.bRepeat && !Did.taken;
                    if (Did.taken)
                    {
                        return;
                    }
                }
                if (In.bPressed && !In.bRepeat)
                {
                    Front([&](FRuinPage& Page)
                    {
                        return Page.bMenu || (&Page != First && Page.Listening() && ruin_document_access_key(Page.Document, Name, "", Mods).taken);
                    });
                }
            });
        }

        static void Deafen()
        {
            if (FWindow* Window = Windowing::TryGetPrimaryWindowHandle())
            {
                Window->OnMouseMove.Remove(Input.Handles[0]);
                Window->OnMouseButton.Remove(Input.Handles[1]);
                Window->OnScroll.Remove(Input.Handles[2]);
                Window->OnChar.Remove(Input.Handles[3]);
                Window->OnKey.Remove(Input.Handles[4]);
            }
        }

        // Asks each page, the one in front first, until one says that it was for it.
        template <typename F>
        static void Front(F&& Ask)
        {
            for (size_t I = Input.Pages.size(); I > 0 && !Ask(*Input.Pages[I - 1]); --I)
            {
            }
        }

        // The page that's typed in: the menu in front, or a page whose text field the player clicked.
        static FRuinPage* Keyboard()
        {
            FRuinPage* Found = nullptr;
            Front([&](FRuinPage& Page)
            {
                RuinTextInput Field;
                if (Page.Listening() && (Page.bMenu || ruin_document_text_input(Page.Document, &Field)))
                {
                    Found = &Page;
                }
                return Found != nullptr;
            });
            return Found;
        }

        static void Move()
        {
            bool bTaken = std::any_of(Input.Pages.begin(), Input.Pages.end(), [](const FRuinPage* Page) { return Page->Pressed != 0; });
            Front([&](FRuinPage& Page)
            {
                FVector2 At;
                // One that has a button down has the mouse wherever it goes.
                if (Page.Mouse(At) && (!bTaken || Page.Pressed != 0))
                {
                    bTaken |= ruin_document_pointer_move(Page.Document, At.x, At.y).taken;
                }
                else
                {
                    ruin_document_pointer_leave(Page.Document);
                }
                return false;
            });
        }

        static void Press(uint32 Button, bool bDown)
        {
            const uint32 Bit = 1u << Button;
            bool bTaken = std::any_of(Input.Pages.begin(), Input.Pages.end(), [](const FRuinPage* Page) { return Page->Pressed != 0; });
            Front([&](FRuinPage& Page)
            {
                FVector2 At;
                if (!Page.Mouse(At))
                {
                    return false;
                }
                if (!bDown && (Page.Told & Bit) != 0)
                {
                    Page.Told &= ~Bit;
                    Page.Pressed &= ~Bit;
                    ruin_document_pointer_up(Page.Document, At.x, At.y, Button);
                }
                // A page hears of a press beside what it shows too, unless another page had it: that closes its open popover.
                if (bDown && (!bTaken || Page.Pressed != 0))
                {
                    Page.Told |= Bit;
                    if (ruin_document_pointer_down(Page.Document, At.x, At.y, Button).taken)
                    {
                        Page.Pressed |= Bit;
                        bTaken = true;
                    }
                }
                return false;
            });
        }

        bool Listening() const
        {
            CWorld* Shown = World.Get();
            return Document != nullptr && Shown != nullptr && Shown->GetInput() != nullptr && Shown->GetInput()->IsReceivingInput();
        }

        // Where the mouse is in the world's picture. Nowhere while the game has it, to look around with.
        bool Mouse(FVector2& At) const
        {
            if (!Listening() || World.Get()->GetInput()->GetMouseMode() != EMouseMode::Normal)
            {
                return false;
            }
            At = World.Get()->GetInput()->GetMousePosition();
            return true;
        }

        // Lumina's name for each of a page's buttons, in the order of the web's standard gamepad.
        static constexpr EGamepadButton kPadButtons[] = {
            EGamepadButton::FaceBottom, EGamepadButton::FaceRight, EGamepadButton::FaceLeft, EGamepadButton::FaceTop,
            EGamepadButton::LeftShoulder, EGamepadButton::RightShoulder, EGamepadButton::LeftTrigger, EGamepadButton::RightTrigger,
            EGamepadButton::Back, EGamepadButton::Start, EGamepadButton::LeftThumb, EGamepadButton::RightThumb,
            EGamepadButton::DPadUp, EGamepadButton::DPadDown, EGamepadButton::DPadLeft, EGamepadButton::DPadRight,
        };

        // Which of them are down, a bit for each.
        static uint32 PadButtons(CInputSubsystem& Devices)
        {
            uint32 Down = 0;
            for (uint32 I = 0; Devices.IsGamepadConnected() && I < std::size(kPadButtons); ++I)
            {
                Down |= uint32(Devices.IsGamepadButtonDown(kPadButtons[I])) << I;
            }
            return Down;
        }

        static void TakePad(CInputSubsystem& Devices)
        {
            const uint32 Down = PadButtons(Devices);
            for (uint32 I = 0; Down != Input.Held; ++I)
            {
                if (((Down ^ Input.Held) >> I & 1) == 0)
                {
                    continue;
                }
                const bool bDown = (Down >> I & 1) != 0;
                Input.Held ^= 1u << I;
                FRuinPage* First = Keyboard();
                if (First != nullptr)
                {
                    const RuinResponse Did = ruin_document_pad_button(First->Document, I, bDown ? RUIN_PRESS_DOWN : RUIN_PRESS_UP);
                    const bool bBackButton = kPadButtons[I] == EGamepadButton::FaceRight || kPadButtons[I] == EGamepadButton::Start;
                    First->bBack |= First->bMenu && bBackButton && bDown && !Did.taken;
                    if (Did.taken)
                    {
                        continue;
                    }
                }
                if (bDown)
                {
                    Front([&](FRuinPage& Page)
                    {
                        return Page.bMenu || (&Page != First && Page.Listening() && ruin_document_access_pad_button(Page.Document, I).taken);
                    });
                }
            }
        }

        void TakeSticks(CInputSubsystem& Devices)
        {
            const float Sticks[] = {
                Devices.GetGamepadAxis(EGamepadAxis::LeftX), -Devices.GetGamepadAxis(EGamepadAxis::LeftY),
                Devices.GetGamepadAxis(EGamepadAxis::RightX), -Devices.GetGamepadAxis(EGamepadAxis::RightY),
            };
            for (uint32 I = 0; I < std::size(Sticks); ++I)
            {
                if (Sticks[I] != Axes[I])
                {
                    Axes[I] = Sticks[I];
                    ruin_document_pad_axis(Document, I, Sticks[I]);
                }
            }
        }

        static size_t Utf8(uint32 Letter, char* Out)
        {
            if (Letter < 0x80)
            {
                Out[0] = char(Letter);
                return 1;
            }
            const size_t Count = Letter < 0x800 ? 2 : Letter < 0x10000 ? 3 : 4;
            for (size_t I = Count - 1; I > 0; --I)
            {
                Out[I] = char(0x80 | (Letter & 0x3F));
                Letter >>= 6;
            }
            Out[0] = char((0xF00 >> Count & 0xFF) | Letter);
            return Count;
        }

        // Where this file is, with the shaders beside it.
        static std::string ShaderFolder() { return std::filesystem::path(__FILE__).parent_path().generic_string(); }

        // What the pages share: which there are, the one opened last at the end, and the gamepad's buttons that are down.
        struct FInput
        {
            std::vector<FRuinPage*> Pages;
            FDelegateHandle         Handles[5];
            uint32                  Held = 0;
        };
        static inline FInput Input;

        FLuminaReflection                 Reflection;
        FRuinBackend                      Backend;
        std::unique_ptr<ruin::ByName>     Binding;
        RuinDocument*                     Document = nullptr;
        RuinCore*                         Core = nullptr;
        TWeakObjectPtr<CObject>           Game;
        TWeakObjectPtr<CWorld>            World;
        FRenderCallbackHandle             Callback;
        FDelegateHandle                   Pumped;
        FDelegateHandle                   Ending;
        uint64                            Lease = 0;
        // The mouse's buttons that went down on what this page takes, and all that it was told of.
        uint32                            Pressed = 0;
        uint32                            Told = 0;
        RuinTakes                         Takes = RUIN_TAKES_SHOWN;
        float                             Axes[4] = {};
        uint32                            PlayingWith = RUIN_PAD_NONE;
        bool                              bMenu = false;
        bool                              bBack = false;
        std::string                       ToFocus;
        std::string                       File;
        std::filesystem::file_time_type   Saved;
        std::chrono::steady_clock::time_point Start = std::chrono::steady_clock::now();
        std::chrono::steady_clock::time_point Looked = Start;
    };
}
