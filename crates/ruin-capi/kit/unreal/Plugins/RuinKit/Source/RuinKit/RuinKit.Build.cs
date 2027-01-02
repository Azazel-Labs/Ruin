// Ruin's C API in Unreal, from a package that someone built for the platform (docs/consoles.md in Ruin's repository). It
// runs no cargo and knows no platform: the packages in the project's RuinPackages folder, or in the folder that
// RUIN_PACKAGES names, each say what they're for, and this takes the one for the target being built, or stops and says why
// there's none. It never takes one for another platform, nor a development library for a Shipping target.

using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Security.Cryptography;
using EpicGames.Core;
using UnrealBuildTool;

public class RuinKit : ModuleRules
{
	public RuinKit(ReadOnlyTargetRules Target) : base(Target)
	{
		PCHUsage = PCHUsageMode.UseExplicitOrSharedPCHs;
		PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "InputCore", "SlateCore", "RuinRender" });
		PrivateDependencyModuleNames.AddRange(new string[] { "Slate", "RenderCore", "RHI" });

		string Kit = Path.GetFullPath(Path.Combine(ModuleDirectory, "..", ".."));
		// Private: only this module links the library, so only it can call the C API. Others use FRuinPage.
		PrivateIncludePaths.Add(Path.Combine(Kit, "Kit", "include"));
		LinkPackage(Target, Kit);
	}

	/// <summary>A folder with a ruin-package.json, and what that says.</summary>
	private class Package
	{
		public string Dir;
		public string Manifest;
		public JsonObject Says;
		public string Platform;
		public string Configuration;
	}

	private void LinkPackage(ReadOnlyTargetRules Target, string Kit)
	{
		string KitFile = Path.Combine(Kit, "Kit", "ruin-kit.json");
		JsonObject Ours = Read(KitFile);
		string Root = Environment.GetEnvironmentVariable("RUIN_PACKAGES");
		if (string.IsNullOrEmpty(Root))
		{
			if (Target.ProjectFile == null)
			{
				throw new BuildException("Ruin: RUIN_PACKAGES has to name the folder with Ruin's packages, as this target has no project");
			}
			Root = Path.Combine(Target.ProjectFile.Directory.FullName, "RuinPackages");
		}

		List<Package> All = new List<Package>();
		if (Directory.Exists(Root))
		{
			// In order, so that which one is taken doesn't depend on the disk.
			foreach (string Dir in Directory.GetDirectories(Root).OrderBy(D => D, StringComparer.Ordinal))
			{
				string Manifest = Path.Combine(Dir, "ruin-package.json");
				if (File.Exists(Manifest))
				{
					JsonObject Says = Read(Manifest);
					All.Add(new Package { Dir = Dir, Manifest = Manifest, Says = Says, Platform = Text(Says, Manifest, "platform"), Configuration = Text(Says, Manifest, "configuration") });
				}
			}
		}
		Package Taken = Choose(Target, All, Root);
		ExternalDependencies.Add(KitFile);
		ExternalDependencies.Add(Taken.Manifest);
		Compare(Ours, KitFile, Taken, Kit);
		if (Target.Configuration == UnrealTargetConfiguration.Shipping && List(Taken.Says, Taken.Manifest, "features").Contains("inspector"))
		{
			throw new BuildException("Ruin: the library at " + Taken.Dir + " has the development inspector in it, which no Shipping game may have");
		}

		// Inside the package: a path that leads out of it is someone's own disk.
		string Named = Text(Taken.Says, Taken.Manifest, "library");
		if (Path.IsPathRooted(Named) || Named.Split('/', '\\').Contains(".."))
		{
			throw new BuildException("Ruin: " + Taken.Manifest + " names a library outside its package: " + Named);
		}
		string Library = Path.GetFullPath(Path.Combine(Taken.Dir, Named));
		if (!File.Exists(Library))
		{
			throw new BuildException("Ruin: the package at " + Taken.Dir + " has no " + Named + ", which its manifest names");
		}
		string Is = Sha256(Library);
		string Should = Text(Taken.Says, Taken.Manifest, "library_sha256");
		if (Is != Should)
		{
			throw new BuildException("Ruin: " + Library + " isn't the library that its manifest is about: its SHA-256 is " + Is + ", not " + Should);
		}
		ExternalDependencies.Add(Library);
		PublicAdditionalLibraries.Add(Library);
		// The license of the emoji font, when the library has it, beside the game's program.
		string Emoji = Path.GetFullPath(Path.Combine(Taken.Dir, "NotoColorEmoji-OFL.txt"));
		if (File.Exists(Emoji)) { RuntimeDependencies.Add("$(BinaryOutputDir)/NotoColorEmoji-OFL.txt", Emoji, StagedFileType.NonUFS); }
		PublicSystemLibraries.AddRange(List(Taken.Says, Taken.Manifest, "system_libraries"));

		// Unreal takes a linker's options from the target alone.
		string Given = Target.AdditionalLinkerArguments ?? "";
		string[] Missing = List(Taken.Says, Taken.Manifest, "link_options").Where(O => !Given.Contains(O) && !IsUnreals(Target, O)).ToArray();
		if (Missing.Length > 0)
		{
			throw new BuildException("Ruin: the package at " + Taken.Dir + " needs the linker options \"" + string.Join(" ", Missing)
				+ "\": add them to AdditionalLinkerArguments in the project's Target.cs");
		}
		Console.WriteLine("Ruin " + Text(Taken.Says, Taken.Manifest, "ruin") + " for " + Taken.Platform + ", " + Taken.Configuration + ": " + Library);
	}

	/// <summary>
	/// The package for the target: its platform's by Unreal's own name, or on a desktop by the one that `cargo xtask package`
	/// gives this computer. Of the target's own configuration when there is one, else a shipping or release library, which any
	/// target may link. No other: a Shipping target would get a development library.
	/// </summary>
	private static Package Choose(ReadOnlyTargetRules Target, List<Package> All, string Root)
	{
		List<string> Platforms = new List<string> { Target.Platform.ToString() };
		string Processor = Target.Architecture == UnrealArch.Arm64 ? "aarch64" : "x86_64";
		if (Target.Platform == UnrealTargetPlatform.Win64) { Platforms.Add("windows-" + Processor); }
		if (Target.Platform == UnrealTargetPlatform.Linux || Target.Platform == UnrealTargetPlatform.LinuxArm64) { Platforms.Add("linux-" + Processor); }
		if (Target.Platform == UnrealTargetPlatform.Mac) { Platforms.Add("macos-" + Processor); }
		string[] Configurations = { Target.Configuration.ToString(), "shipping", "release" };
		foreach (string Platform in Platforms)
		{
			foreach (string Configuration in Configurations)
			{
				List<Package> Fit = All.FindAll(P => P.Platform == Platform && P.Configuration.Equals(Configuration, StringComparison.OrdinalIgnoreCase));
				if (Fit.Count > 1)
				{
					throw new BuildException("Ruin: two packages are for " + Platform + ", " + Configuration + ": " + Fit[0].Dir + " and " + Fit[1].Dir + ". Leave one");
				}
				if (Fit.Count == 1) { return Fit[0]; }
			}
		}
		string Have = All.Count == 0 ? "no packages at all" : string.Join("; ", All.Select(P => P.Platform + ", " + P.Configuration));
		throw new BuildException("Ruin: there's no package for " + string.Join(" or ", Platforms) + " that a " + Target.Configuration
			+ " target can use in " + Root + " (it has " + Have + "). Whoever builds Ruin for the platform makes one with `cargo xtask package`");
	}

	/// <summary>Stops when the package and the kit aren't made from the same Ruin, or the kit was changed.</summary>
	private static void Compare(JsonObject Ours, string KitFile, Package Taken, string Kit)
	{
		foreach ((string Name, string What) in new[] { ("format", "manifest format"), ("abi", "C API (RUIN_ABI_VERSION)") })
		{
			if (!Ours.TryGetIntegerField(Name, out int Need) || !Taken.Says.TryGetIntegerField(Name, out int Have) || Need != Have)
			{
				throw new BuildException("Ruin: the package at " + Taken.Dir + " isn't of this kit's " + What + ". Take both from the same version of Ruin");
			}
		}
		string Version = Text(Ours, KitFile, "ruin");
		string Its = Text(Taken.Says, Taken.Manifest, "ruin");
		if (Version != Its)
		{
			throw new BuildException("Ruin: the package at " + Taken.Dir + " is Ruin " + Its + ", and this kit is Ruin " + Version + ". Take both from the same version of Ruin");
		}
		JsonObject Need2 = Object(Ours, KitFile, "interface");
		JsonObject Have2 = Object(Taken.Says, Taken.Manifest, "interface");
		foreach (string File in Need2.KeyNames)
		{
			string Need = Need2.GetStringField(File);
			if (!Have2.TryGetStringField(File, out string Have) || Have != Need)
			{
				throw new BuildException("Ruin: the package at " + Taken.Dir + " was built with another " + File + " than this kit's. Take both from the same commit of Ruin");
			}
			string Copy = CopyOf(File, Kit);
			if (Copy != null && TextSha256(Copy) != Need)
			{
				throw new BuildException("Ruin: " + Copy + " was changed since the kit was made");
			}
		}
		if (Text(Taken.Says, Taken.Manifest, "panic") != "unwind")
		{
			throw new BuildException("Ruin: a panic in the library at " + Taken.Dir + " would end the game: it has to be built with panic = \"unwind\"");
		}
	}

	/// <summary>Where this plugin has a file that the kit and the package agree on, if it does.</summary>
	private static string CopyOf(string File, string Kit)
	{
		switch (File)
		{
			case "include/ruin.h": return Path.Combine(Kit, "Kit", "include", "ruin.h");
			case "shaders/ruin_paint.hlsl": return Path.Combine(Kit, "Shaders", "Private", "RuinPaintMath.ush");
			case "shaders/ruin_world.hlsl": return Path.Combine(Kit, "Shaders", "Private", "RuinWorldMath.ush");
			case "shaders/ruin_fx.hlsl": return Path.Combine(Kit, "Shaders", "Private", "RuinFxMath.ush");
			case "shaders/ruin_view3d.hlsl": return Path.Combine(Kit, "Shaders", "Private", "RuinView3DMath.ush");
			default: return null;
		}
	}

	/// <summary>Whether Unreal links with Option anyway: rustc asks for the C runtime that Unreal's Windows targets use.</summary>
	private static bool IsUnreals(ReadOnlyTargetRules Target, string Option)
	{
		return Target.Platform == UnrealTargetPlatform.Win64 && Option.Equals("/defaultlib:msvcrt", StringComparison.OrdinalIgnoreCase);
	}

	private static JsonObject Read(string File)
	{
		try
		{
			return JsonObject.Read(new FileReference(File));
		}
		catch (Exception E)
		{
			throw new BuildException("Ruin: " + File + " can't be read: " + E.Message);
		}
	}

	private static string Text(JsonObject From, string File, string Name)
	{
		return From.TryGetStringField(Name, out string Value) ? Value : throw new BuildException("Ruin: " + File + " can't be read: it has no " + Name);
	}

	private static string[] List(JsonObject From, string File, string Name)
	{
		return From.TryGetStringArrayField(Name, out string[] Value) ? Value : throw new BuildException("Ruin: " + File + " can't be read: it has no " + Name);
	}

	private static JsonObject Object(JsonObject From, string File, string Name)
	{
		return From.TryGetObjectField(Name, out JsonObject Value) ? Value : throw new BuildException("Ruin: " + File + " can't be read: it has no " + Name);
	}

	/// <summary>Of a text with LF alone: source control may have given it this computer's line ends.</summary>
	private static string TextSha256(string File)
	{
		byte[] Bytes = System.IO.File.ReadAllBytes(File);
		return Convert.ToHexString(SHA256.HashData(Bytes.Where(B => B != (byte)'\r').ToArray())).ToLowerInvariant();
	}

	private static string Sha256(string File)
	{
		using FileStream Stream = System.IO.File.OpenRead(File);
		return Convert.ToHexString(SHA256.HashData(Stream)).ToLowerInvariant();
	}
}
