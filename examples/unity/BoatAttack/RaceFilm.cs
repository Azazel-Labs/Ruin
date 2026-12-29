// Films Boat Attack with its Ruin HUD, for the README: starts a race from the main menu, lets the game's own AI steer
// your boat, and saves each frame as a picture. It does nothing unless RUIN_FILM names a folder to put them in.
// RUIN_FILM_SECONDS is how much of the race to film (16), and RUIN_FILM_FROM how far into it to start (-3, the countdown).

using System;
using System.Collections;
using System.Globalization;
using System.IO;
using System.Linq;
using BoatAttack;
using UnityEngine;

public sealed class RaceFilm : MonoBehaviour
{
    const int Rate = 30;
    static readonly (string Name, Color Hull, Color Trim)[] Crew =
    {
        ("You", new Color(1, 0.36f, 0.12f), Color.white),
        ("Erika", new Color(0.13f, 0.6f, 0.95f), Color.white),
        ("Hakeem", new Color(1, 0.8f, 0.1f), new Color(0.1f, 0.1f, 0.12f)),
        ("Sophia", new Color(0.35f, 0.8f, 0.4f), Color.white),
    };

    string folder;

    [RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.AfterSceneLoad)]
    static void Bootstrap()
    {
        var folder = Environment.GetEnvironmentVariable("RUIN_FILM");
        if (string.IsNullOrEmpty(folder))
        {
            return;
        }
        var film = new GameObject("Ruin race film");
        DontDestroyOnLoad(film);
        film.AddComponent<RaceFilm>().folder = folder;
    }

    static float Setting(string name, float otherwise) =>
        float.TryParse(Environment.GetEnvironmentVariable(name), NumberStyles.Float, CultureInfo.InvariantCulture, out var set) ? set : otherwise;

    IEnumerator Start()
    {
        Application.runInBackground = true;
        Directory.CreateDirectory(folder);
        while (!RaceManager.Instance || !AppSettings.Instance)
        {
            yield return null;
        }
        yield return new WaitForSeconds(2);

        RaceManager.SetGameType(RaceManager.GameType.Singleplayer);
        RaceManager.SetLevel(0);
        RaceManager.RaceData.laps = 3;
        for (var i = 0; i < Crew.Length; i++)
        {
            var boat = RaceManager.RaceData.boats[i];
            boat.boatName = Crew[i].Name;
            boat.livery = new BoatLivery { primaryColor = Crew[i].Hull, trimColor = Crew[i].Trim };
            RaceManager.SetHull(i, i % RaceManager.Instance.boats.Length);
        }
        RaceManager.LoadGame();

        while (RaceManager.RaceData.boats.Any(b => !b.Boat))
        {
            yield return null;
        }
        // The game's AI takes the wheel, before the start that it waits for.
        var mine = RaceManager.RaceData.boats[0].BoatObject;
        mine.GetComponent<HumanController>().enabled = false;
        mine.AddComponent<AiController>();

        // From here on each frame is a thirtieth of a second, however long it takes to draw and save.
        Time.captureFramerate = Rate;
        var from = Setting("RUIN_FILM_FROM", -3);
        var waited = 0f;
        var opening = GameObject.FindWithTag("introCameras");
        while (opening && opening.activeInHierarchy)
        {
            yield return null;
        }
        while (RaceManager.RaceStarted ? RaceManager.RaceTime < from : waited - 3 < from)
        {
            waited += Time.deltaTime;
            yield return null;
        }
        var frames = Mathf.RoundToInt(Setting("RUIN_FILM_SECONDS", 16) * Rate);
        Debug.Log($"Filming {frames} frames into {folder}");
        for (var frame = 0; frame < frames; frame++)
        {
            yield return new WaitForEndOfFrame();
            var picture = ScreenCapture.CaptureScreenshotAsTexture();
            File.WriteAllBytes(Path.Combine(folder, $"{frame:00000}.png"), picture.EncodeToPNG());
            Destroy(picture);
        }
        Debug.Log("Filmed");
        Application.Quit();
    }
}
