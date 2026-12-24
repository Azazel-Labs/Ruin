#nullable enable

using System.Collections.Generic;
using Godot;

namespace Ruin;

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
    }

    /// <summary>The element with this <c>id</c>.</summary>
    /// <exception cref="KeyNotFoundException">The page has none.</exception>
    public RuinElement this[string id] =>
        HasElement(id)
            ? new RuinElement(this, id)
            : throw new KeyNotFoundException(
                IsPageLoaded() ? $"The page has no element with the id \"{id}\"" : "No page is open");

    /// <summary>What a form control holds, as a <typeparamref name="T"/>: a string, a number or a bool.</summary>
    public T GetElementValue<[MustBeVariant] T>(string id) => GetElementValue(id).As<T>();

    private Variant CallView(StringName method, params Variant[] args) =>
        _view is null ? default : _view.Call(method, args);
}
