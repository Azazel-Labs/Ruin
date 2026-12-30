#nullable enable

using System;
using System.Collections.Generic;
using System.Globalization;
using Godot;

namespace Ruin;

/// <summary>What a texture's alpha means where it's a picture on a page: see <see cref="RuinPage.SetImageTexture(string, Texture2D, RuinAlpha)"/>.</summary>
public enum RuinAlpha
{
    /// <summary>Nothing: the picture covers what's behind it.</summary>
    Opaque = 0,

    /// <summary>What's behind shows through where the texture's alpha says so.</summary>
    Transparent = 1,
}

/// <summary>What a page keeps from what's behind it: see <see cref="RuinPage.TakesInput"/>.</summary>
public enum RuinTakes
{
    /// <summary>The mouse and touches where it shows something, and all over it when it has a background.</summary>
    Shown = 0,

    /// <summary>The mouse and touches everywhere on it, as a window does.</summary>
    Everywhere = 1,

    /// <summary>Nothing: it only watches.</summary>
    Nothing = 2,
}

/// <summary>
/// Shows an HTML/CSS page drawn by Ruin, sized to the control, and sends it the control's mouse, keyboard and gamepad
/// input. Input the page doesn't take goes on to the rest of the scene.
/// </summary>
/// <remarks>
/// <para>
/// It's an ordinary Godot C# node: add it from the Add Node dialog or with <c>new RuinPage()</c>, or inherit it and
/// override any of Godot's callbacks. They don't take the place of anything of Ruin's, so there's no <c>base</c> call
/// to remember.
/// </para>
/// <para>
/// Elements are named by their <c>id</c> attribute. <c>page["count"].Text = "3"</c> throws when the page has no such
/// element; <c>page.SetElementText("count", "3")</c> returns false.
/// </para>
/// <para>
/// This is <c>RuinView</c>, the node Ruin's extension has for GDScript, under another name: Godot can't have two
/// classes of one name, and a C# class can't inherit an extension's. This one has a <c>RuinView</c> inside that draws
/// on it and takes its input. As a script on a <c>RuinView</c>, it's that node's.
/// </para>
/// </remarks>
[GlobalClass]
public partial class RuinPage : Control
{
    private const string NativeClass = "RuinView";

    /// <summary>The extension's node: null in the editor, where the page doesn't run.</summary>
    private readonly Control? _view;

    public RuinPage()
    {
        if (Engine.IsEditorHint())
        {
            return;
        }
        if (IsClass(NativeClass))
        {
            _view = this;
            Ready += TakeProperties;
            Bind();
            return;
        }
        if (!ClassDB.ClassExists(NativeClass))
        {
            GD.PushError("Ruin's extension isn't loaded: this project needs a ruin.gdextension with a library for "
                + $"{OS.GetName()} ({Engine.GetArchitectureName()})");
            return;
        }
        _view = ClassDB.Instantiate(NativeClass).As<Control>();
        _view.Call("_attach", this);
        Bind();
    }

    /// <summary>
    /// The element with this <c>id</c>. When the page has none, using it throws a <see cref="KeyNotFoundException"/>, but
    /// not <see cref="RuinElement.Exists"/>, which says so.
    /// </summary>
    public RuinElement this[string id] => new(this, id);

    /// <summary>
    /// The row with this key in the list whose <c>id</c> is <paramref name="list"/>, wherever it is by now:
    /// <c>this["shop", "potion"]</c> for <c>&lt;ul id="shop"&gt;&lt;li data-for="item in shop" data-key="item.name"&gt;</c>.
    /// </summary>
    public RuinElement this[string list, string key] => new(this, $"{list} {key}") { Row = (list, key) };

    /// <summary><see cref="this[string, string]"/>, for a key that's a whole number.</summary>
    public RuinElement this[string list, long key] => this[list, key.ToString(CultureInfo.InvariantCulture)];

    /// <summary>What a form control holds, as a <typeparamref name="T"/>: a string, a number or a bool.</summary>
    public T GetElementValue<[MustBeVariant] T>(string id) => GetElementValue(id).As<T>();

    /// <summary>
    /// Gives the page's markup a list of your own objects, for <c>data-for="item in shop"</c>: each field is a name its
    /// rows read, and how to get it.
    /// <code>page.SetList("shop", shop.Items, ("name", i => i.Name), ("price", i => i.Price));</code>
    /// </summary>
    /// <returns>False when no page can read this name.</returns>
    public bool SetList<T>(string name, IEnumerable<T> rows, params (string Name, Func<T, Variant> Get)[] fields)
    {
        var list = new Godot.Collections.Array();
        foreach (var row in rows)
        {
            var record = new Godot.Collections.Dictionary();
            foreach (var (field, get) in fields)
            {
                record[field] = get(row);
            }
            list.Add(record);
        }
        return SetData(name, list);
    }

    /// <summary>Lets the mouse by to the controls behind where the page is empty: see <see cref="TakesInput"/>.</summary>
    public override bool _HasPoint(Vector2 point) =>
        _view is null ? new Rect2(Vector2.Zero, Size).HasPoint(point) : _view.Call("_covers", point).AsBool();

    private Variant CallView(StringName method, params Variant[] args) =>
        _view is null ? default : _view.Call(method, args);
}

/// <summary>What <see cref="RuinPage"/> had, for games that still say it that way.</summary>
/// <remarks>Extensions, as Godot's generated code calls each of a node's own methods, and would get the warning too.</remarks>
public static class RuinPageObsolete
{
    [Obsolete("Say RuinAlpha.Transparent for true.")]
    public static void SetImageTexture(this RuinPage page, string src, Texture2D? texture, bool transparent) =>
        page.SetImageTexture(src, texture, transparent ? RuinAlpha.Transparent : RuinAlpha.Opaque);
}
