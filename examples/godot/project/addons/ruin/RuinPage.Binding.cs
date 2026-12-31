#nullable enable

using System;
using System.Collections.Generic;
using System.Linq;
using System.Reflection;
using Godot;

namespace Ruin;

// A class that inherits RuinPage has the page's values: {{health}} is its Health, and data-on-activated="buy(item)" calls
// its Buy. PageBinder does that. What's here is where the page is found, and what a button by its id does.
public partial class RuinPage
{
    private PageBinder? _binder;
    private Dictionary<string, Action>? _pressed;

    /// <summary>Has the page find its values in this class, when it's a class of the game's.</summary>
    private void Bind()
    {
        if (GetType() == typeof(RuinPage))
        {
            return;
        }
        _binder = new PageBinder(this, _view!);
        _view!.Call("_follow", Callable.From<string, Variant, Variant>(_binder.Asked));
        if (_view.Get(Native.Page).AsString().Length == 0 && OwnPage() is string page)
        {
            Page = page;
        }
    }

    /// <summary>
    /// The page beside the class's file, by its name: <c>PauseMenu.cs</c> has <c>PauseMenu.html</c>,
    /// <c>pause_menu.html</c> or <c>pause-menu.html</c>.
    /// </summary>
    private string? OwnPage()
    {
        string? script = GetType().GetCustomAttribute<ScriptPathAttribute>(false)?.Path;
        if (script is null)
        {
            return null;
        }
        string folder = script.GetBaseDir();
        string name = script.GetFile().GetBaseName();
        string snake = string.Concat(name.Select((c, i) => i > 0 && char.IsUpper(c) && !char.IsUpper(name[i - 1]) ? $"_{c}" : $"{c}"))
            .ToLowerInvariant();
        // Listed, as Windows would find shop.html by the name Shop.html, and another system wouldn't.
        string[] files = DirAccess.GetFilesAt(folder);
        return new[] { name, snake, snake.Replace('_', '-'), name.ToLowerInvariant() }
            .Select(file => file + ".html")
            .Where(files.Contains)
            .Select(file => folder.PathJoin(file))
            .FirstOrDefault();
    }

    /// <summary>Calls <paramref name="action"/> when the element with this id is pressed, on this page and the next.</summary>
    internal void Listen(string id, Action? action)
    {
        if (_pressed is null)
        {
            _pressed = new Dictionary<string, Action>();
            Activated += pressed =>
            {
                if (_pressed.TryGetValue(pressed, out var heard))
                {
                    heard();
                }
            };
            PageLoaded += () =>
            {
                foreach (string missing in _pressed.Keys.Where(k => !HasElement(k)))
                {
                    _view!.Call("_warn", $"{GetType().Name} waits for \"{missing}\" to be pressed, and the page has no element with that id");
                }
            };
        }
        _pressed[id] = _pressed.GetValueOrDefault(id) + action!;
    }

    internal void Unlisten(string id, Action? action)
    {
        if (_pressed is null || !_pressed.TryGetValue(id, out var all))
        {
            return;
        }
        if (all - action is Action left)
        {
            _pressed[id] = left;
        }
        else
        {
            _pressed.Remove(id);
        }
    }
}
