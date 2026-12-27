import { LazyPlugin, NativeAbility } from "@ohos-rs/ability";
import { AppControlPlugin } from "@ohos-rs/ability-plugin-app-control";
import { ClipboardPlugin } from "@ohos-rs/ability-plugin-clipboard";
import { FilesPlugin } from "@ohos-rs/ability-plugin-files";
import { PermissionPlugin } from "@ohos-rs/ability-plugin-permission";
import { UrlPlugin } from "@ohos-rs/ability-plugin-url";
import { WindowPlugin } from "@ohos-rs/ability-plugin-window";
import type { KeyboardAvoidMode, window } from "@kit.ArkUI";

/** KeyboardAvoidMode.NONE, which only the compiler knows by name. */
const NONE = 4 as KeyboardAvoidMode;

/** What HarmonyOS opens the app through. It only gives the Rust library its window: the page and all else is there. */
export default class EntryAbility extends NativeAbility {
  /** libruin_harmony.so, which Cargo makes. */
  public moduleName: string = "ruin_harmony";
  /** What winit's window asks the system through. It wants all six, used or not. */
  public bridgePlugins = [
    new LazyPlugin(() => new WindowPlugin()),
    new LazyPlugin(() => new ClipboardPlugin()),
    new LazyPlugin(() => new UrlPlugin()),
    new LazyPlugin(() => new FilesPlugin()),
    new LazyPlugin(() => new AppControlPlugin()),
    new LazyPlugin(() => new PermissionPlugin()),
  ];

  protected override async loadWindowStageContent(stage: window.WindowStage): Promise<void> {
    // The page is under the system's bars and keyboard too, and keeps clear of them itself. The system would shrink the
    // window over the keyboard, and stretch the picture that's on it until there's another.
    const main = stage.getMainWindowSync();
    await main.setWindowLayoutFullScreen(true);
    await super.loadWindowStageContent(stage);
    main.getUIContext().setKeyboardAvoidMode(NONE);
  }
}
