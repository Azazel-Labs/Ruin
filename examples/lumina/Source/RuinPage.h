#pragma once

// A page over the game's screen, whose values and handlers are those of the object that opens it (RuinByName.h):
//
//     void OnWorldReady() override { Page.Open(this, "Source/shop.html"); }
//     RuinLumina::FRuinPage Page;
//
// That's all: the page reads the object each frame, is drawn over the world's finished picture, and closes with the
// object. As a menu it also has the mouse, the keyboard and the gamepad: `Page.Open(this, "Source/shop.html", ERuinPage::Menu)`.
// Saving the page's file shows at once.

#include "RuinBackend.h"
#include "RuinByName.h"

#include "Core/Delegates/CoreDelegates.h"
#include "Core/Engine/Engine.h"
#include "Core/Windows/Window.h"
#include "Core/Windows/WindowInput.h"
#include "Input/Gamepad.h"
#include "Log/Log.h"
#include "World/Scene/RenderScene/RenderCallbacks.h"
#include "World/Subsystems/InputSubsystem.h"
#include "World/World.h"

#include <chrono>
#include <filesystem>
#include <memory>
#include <string>

namespace RuinLumina
{
    enum class ERuinPage : uint8
    {
        // Shown over the game, which keeps the mouse and the keyboard.
        Hud,
        // Shows the cursor, and has the mouse, the keyboard and the gamepad while it's open. The game reads them still, as with
        // Lumina's own menus: pause it, or push a layer of actions that blocks its own.
        Menu,
    };

    class FRuinPage
    {
    public:
        FRuinPage() = default;
        ~FRuinPage() { Close(); }
        LE_NO_COPYMOVE(FRuinPage);

        // Shows the page of an object that has a world: a subsystem's or a script's own, usually `this`. The path is from the
        // project's folder. False, and an error in the log, when there's no such page. Call it on the game's thread.
        template <typename T>
        bool Open(T* Owner, const char* Path, ERuinPage Kind = ERuinPage::Hud)
        {
            return Open(Owner->GetWorld(), Owner, Path, Kind);
        }

        bool Open(CWorld* InWorld, CObject* Owner, const char* Path, ERuinPage Kind = ERuinPage::Hud)
        {
            Close();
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
            Callback = InWorld->AddRenderCallback(ERenderStage::Overlay, [this](FRenderContext& Context) { Draw(Context); }, "Ruin");
            // After a frame's input has come, and before the game's own update.
            Pumped = FCoreDelegates::Get().OnInputPumped.AddLambda([this] { TakeInput(); });
            // Its textures go before the GPU does, if the game ends with the page open.
            Ending = FCoreDelegates::OnEngineShutdownStarted.AddLambda([this] { Close(); });
            if (bMenu)
            {
                Listen();
            }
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
                Deafen();
            }
            RHI::WaitDeviceIdle();
            Backend.Shutdown();
            ruin_core_free(Core);
            ruin_document_free(Document);
            Core = nullptr;
            Document = nullptr;
        }

        bool IsOpen() const { return Document != nullptr; }

        // The page itself, for the rest of ruin.h, or null while it's closed.
        RuinDocument* GetDocument() const { return Document; }

    private:
        // Opens the file, or opens it again after it was saved.
        bool Load()
        {
            RuinDocument* New = ruin_document_open(File.c_str(), File.size());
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
            if (bMenu)
            {
                CInputSubsystem* Input = World.Get()->GetInput();
                if (Lease == 0)
                {
                    Lease = Input->AcquireInputMode(EInputMode::GameAndUI, EMouseMode::Normal);
                }
                TakePad(*Input);
            }
            // Nothing of this object may be used after it says no.
            (void)Binding->take_events();
        }

        void Draw(FRenderContext& Context)
        {
            const FRenderTexture& Screen = Context.SceneColor;
            if (Binding == nullptr || Game.Get() == nullptr || !Screen.IsValid())
            {
                return;
            }
            Binding->flush();
            const std::chrono::duration<double> Time = std::chrono::steady_clock::now() - Start;
            CheckStatus(ruin_document_set_time(Document, Time.count()), "set the time");
            FWindow* Window = Windowing::TryGetPrimaryWindowHandle();
            const float Density = Window != nullptr ? std::max(Window->GetContentScale(), 1.0f) : 1.0f;
            Check(ruin_document_update(Document, Screen.Extent.x, Screen.Extent.y, Density) != RUIN_DAMAGE_ERROR, "update the page");
            CheckStatus(ruin_core_update(Core, Document), "read the page");
            Backend.Upload(Context.CmdList, Core);
            Backend.Draw(Context.CmdList, Core, Document, Screen.Texture, Screen.Format, Screen.Extent.x, Screen.Extent.y, true, nullptr,
                         nullptr);
        }

        // A menu's input, as the window hears of it.
        void Listen()
        {
            FWindow* Window = Windowing::TryGetPrimaryWindowHandle();
            if (Window == nullptr)
            {
                return;
            }
            Handles[0] = Window->OnMouseMove.AddLambda([this](FWindow*, const FMouseMoveInput&)
            {
                if (FVector2 At; Mouse(At))
                {
                    ruin_document_pointer_move(Document, At.x, At.y);
                }
                else
                {
                    ruin_document_pointer_leave(Document);
                }
            });
            Handles[1] = Window->OnMouseButton.AddLambda([this](FWindow*, const FMouseButtonInput& In)
            {
                const int Index = int(In.Button);
                FVector2 At;
                if (Index > 2 || !Mouse(At))
                {
                    return;
                }
                const uint32 Button = Index == 1 ? RUIN_BUTTON_SECONDARY : Index == 2 ? RUIN_BUTTON_MIDDLE : RUIN_BUTTON_PRIMARY;
                In.bPressed ? ruin_document_pointer_down(Document, At.x, At.y, Button)
                            : ruin_document_pointer_up(Document, At.x, At.y, Button);
            });
            Handles[2] = Window->OnScroll.AddLambda([this](FWindow*, const FMouseScrollInput& In)
            {
                // A notch up is positive here and scrolls up, and Ruin's dy is a browser's deltaY.
                if (FVector2 At; Mouse(At))
                {
                    ruin_document_wheel_lines(Document, 0.0f, -In.Delta);
                }
            });
            Handles[3] = Window->OnChar.AddLambda([this](FWindow*, uint32 Letter)
            {
                if (Listening())
                {
                    char Text[4];
                    ruin_document_text(Document, Text, Utf8(Letter, Text));
                }
            });
            Handles[4] = Window->OnKey.AddLambda([this](FWindow*, const FKeyInput& In)
            {
                // Lumina's key codes are GLFW's. What a key types comes through OnChar.
                const RuinStr Name = ruin_key_name_glfw(int32_t(In.Key));
                if (Name.len != 0 && Listening())
                {
                    const uint32 Mods = (In.bShift ? RUIN_MOD_SHIFT : 0u) | (In.bCtrl ? RUIN_MOD_CTRL : 0u) |
                                        (In.bAlt ? RUIN_MOD_ALT : 0u) | (In.bSuper ? RUIN_MOD_META : 0u);
                    ruin_document_key(Document, Name.ptr, Name.len, "", 0, In.bPressed, In.bRepeat, Mods);
                }
            });
        }

        void Deafen()
        {
            FWindow* Window = Windowing::TryGetPrimaryWindowHandle();
            if (Window != nullptr && bMenu)
            {
                Window->OnMouseMove.Remove(Handles[0]);
                Window->OnMouseButton.Remove(Handles[1]);
                Window->OnScroll.Remove(Handles[2]);
                Window->OnChar.Remove(Handles[3]);
                Window->OnKey.Remove(Handles[4]);
            }
        }

        bool Listening() const
        {
            CWorld* Shown = World.Get();
            return Document != nullptr && Shown != nullptr && Shown->GetInput() != nullptr && Shown->GetInput()->IsReceivingInput();
        }

        // Where the mouse is in the world's picture.
        bool Mouse(FVector2& At) const
        {
            if (!Listening())
            {
                return false;
            }
            At = World.Get()->GetInput()->GetMousePosition();
            return true;
        }

        void TakePad(CInputSubsystem& Input)
        {
            // In the order of the web's standard gamepad.
            static constexpr EGamepadButton Buttons[] = {
                EGamepadButton::FaceBottom, EGamepadButton::FaceRight, EGamepadButton::FaceLeft, EGamepadButton::FaceTop,
                EGamepadButton::LeftShoulder, EGamepadButton::RightShoulder, EGamepadButton::LeftTrigger, EGamepadButton::RightTrigger,
                EGamepadButton::Back, EGamepadButton::Start, EGamepadButton::LeftThumb, EGamepadButton::RightThumb,
                EGamepadButton::DPadUp, EGamepadButton::DPadDown, EGamepadButton::DPadLeft, EGamepadButton::DPadRight,
            };
            const bool bPad = Input.IsGamepadConnected();
            for (uint32 I = 0; I < std::size(Buttons); ++I)
            {
                const bool bDown = bPad && Input.IsGamepadButtonDown(Buttons[I]);
                if (bDown != ((Held >> I & 1) != 0))
                {
                    Held ^= 1u << I;
                    ruin_document_pad_button(Document, I, bDown);
                }
            }
            const float Sticks[] = {
                Input.GetGamepadAxis(EGamepadAxis::LeftX), -Input.GetGamepadAxis(EGamepadAxis::LeftY),
                Input.GetGamepadAxis(EGamepadAxis::RightX), -Input.GetGamepadAxis(EGamepadAxis::RightY),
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
        FDelegateHandle                   Handles[5];
        uint64                            Lease = 0;
        uint32                            Held = 0;
        float                             Axes[4] = {};
        bool                              bMenu = false;
        std::string                       File;
        std::filesystem::file_time_type   Saved;
        std::chrono::steady_clock::time_point Start = std::chrono::steady_clock::now();
        std::chrono::steady_clock::time_point Looked = Start;
    };
}
