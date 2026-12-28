// Builds the game that PlayerTests.cs tests. player_tests.py calls it, and puts back what it changes in the project:
//     Unity -batchmode -projectPath examples/unity -executeMethod PlayerTestBuild.Build
//         -testBackend IL2CPP|Mono -testStripping Minimal|Low|Medium|High -testGame <path of the .exe>

using System;
using System.IO;
using UnityEditor;
using UnityEditor.Build;
using UnityEditor.Build.Reporting;
using UnityEditor.SceneManagement;
using UnityEngine;

public static class PlayerTestBuild
{
    public static void Build()
    {
        try
        {
            EditorApplication.Exit(Run() ? 0 : 1);
        }
        catch (Exception e)
        {
            Debug.LogException(e);
            EditorApplication.Exit(1);
        }
    }

    static bool Run()
    {
        bool il2cpp = Argument("-testBackend") == "IL2CPP";
        var stripping = (ManagedStrippingLevel)Enum.Parse(typeof(ManagedStrippingLevel), Argument("-testStripping"));

        const string Scene = "Assets/PlayerTests/PlayerTests.unity";
        var scene = EditorSceneManager.NewScene(NewSceneSetup.DefaultGameObjects, NewSceneMode.Single);
        EditorSceneManager.SaveScene(scene, Scene);

        var target = NamedBuildTarget.Standalone;
        PlayerSettings.SetScriptingBackend(target, il2cpp ? ScriptingImplementation.IL2CPP : ScriptingImplementation.Mono2x);
        PlayerSettings.SetManagedStrippingLevel(target, stripping);
        var report = BuildPipeline.BuildPlayer(new BuildPlayerOptions
        {
            scenes = new[] { Scene },
            locationPathName = Path.GetFullPath(Argument("-testGame")),
            target = BuildTarget.StandaloneWindows64,
            targetGroup = BuildTargetGroup.Standalone,
        });
        var s = report.summary;
        Debug.Log($"player tests: build {s.result}, {s.totalErrors} errors, {s.totalTime.TotalSeconds:0} s, {s.totalSize / 1048576} MB");
        return s.result == BuildResult.Succeeded;
    }

    static string Argument(string name)
    {
        string[] args = Environment.GetCommandLineArgs();
        int at = Array.IndexOf(args, name);
        return at >= 0 && at + 1 < args.Length ? args[at + 1] : throw new ArgumentException($"{name} is missing");
    }
}
