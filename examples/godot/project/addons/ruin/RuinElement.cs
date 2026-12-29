#nullable enable

using System;
using System.Collections.Generic;
using Godot;

namespace Ruin;

/// <summary>
/// An element of a <see cref="RuinPage"/>, from <c>page["id"]</c>, or a row of a list, from <c>page["list", "key"]</c>. It's
/// the page and a name, no more, so it stays good when the page is opened again.
/// </summary>
/// <param name="Page">The page it's looked for in, each time it's used.</param>
/// <param name="Id">
/// What <see cref="RuinPage"/>'s own methods take for it: its <c>id</c>, or for a row the list's <c>id</c>, a space and its key.
/// </param>
/// <exception cref="KeyNotFoundException">
/// The page has no such element. Everything here throws it, but <see cref="Exists"/>.
/// </exception>
public sealed record RuinElement(RuinPage Page, string Id)
{
    /// <summary>The list and the key, when it's a row.</summary>
    internal (string List, string Key)? Row { get; init; }

    /// <summary>Whether the page has it.</summary>
    public bool Exists => Page.HasElement(Id);

    /// <summary>
    /// It was pressed: clicked, or activated by a key or a gamepad. Unlike the rest here it can be asked for before the page
    /// is open, and holds for the pages opened after it. A page without the element is a warning when it opens.
    /// <code>this["pause"].Pressed += Pause;</code>
    /// </summary>
    /// <exception cref="NotSupportedException">It's a row: those come and go. Say <c>data-on-activated="buy(item)"</c> on it.</exception>
    public event Action Pressed
    {
        add
        {
            if (Row is not null)
            {
                throw new NotSupportedException("A row has no Pressed: say data-on-activated=\"buy(item)\" on it in the page");
            }
            Page.Listen(Id, value);
        }
        remove => Page.Unlisten(Id, value);
    }

    /// <summary>Its text. See <see cref="RuinPage.SetElementText"/> for one with other elements in it.</summary>
    public string Text
    {
        get
        {
            string text = Page.GetElementText(Id);
            Found(text.Length > 0);
            return text;
        }
        set => Found(Page.SetElementText(Id, value));
    }

    /// <summary>What it holds, when it's a form control. See <see cref="RuinPage.GetElementValue(string)"/>.</summary>
    public Variant Value
    {
        get
        {
            Variant value = Page.GetElementValue(Id);
            Found(value.VariantType != Variant.Type.Nil);
            return value;
        }
        set => Found(Page.SetElementValue(Id, value));
    }

    /// <summary>Whether it's a checkbox or a radio button and checked.</summary>
    public bool Checked
    {
        get => Value is { VariantType: Variant.Type.Bool } value && value.AsBool();
        set => Value = value;
    }

    /// <summary>Where it was drawn in the last frame, in the page's own coordinates.</summary>
    public Rect2 Rect
    {
        get
        {
            Rect2 rect = Page.GetElementRect(Id);
            Found(rect != default);
            return rect;
        }
    }

    /// <summary>Replaces what's in it with <paramref name="html"/>.</summary>
    public void SetHtml(string html) => Found(Page.SetElementHtml(Id, html));

    /// <summary>Adds <paramref name="html"/> after what's in it.</summary>
    public void Append(string html) => Found(Page.AppendElementHtml(Id, html));

    /// <summary>Removes it from the page.</summary>
    public void Remove() => Found(Page.RemoveElement(Id));

    /// <summary>Turns a class on or off.</summary>
    public void SetClass(string name, bool on = true) => Found(Page.SetElementClass(Id, name, on));

    public bool HasClass(string name) => Found(Page.HasElementClass(Id, name));

    /// <summary>An attribute, or null when it hasn't got it.</summary>
    public string? GetAttribute(string name)
    {
        string value = Page.GetElementAttribute(Id, name);
        return value.Length > 0 || Found(Page.HasElementAttribute(Id, name)) ? value : null;
    }

    /// <summary>Sets an attribute, or takes it away when <paramref name="value"/> is null.</summary>
    public void SetAttribute(string name, string? value) =>
        Found(value is null ? Page.RemoveElementAttribute(Id, name) : Page.SetElementAttribute(Id, name, value));

    /// <summary>Sets a CSS property of its own, or takes it away when <paramref name="value"/> is empty.</summary>
    public void SetStyle(string property, string value) => Found(Page.SetElementStyle(Id, property, value));

    /// <summary>Clicks it, as a user would. Returns whether that did anything.</summary>
    public bool Activate() => Found(Page.ActivateElement(Id));

    /// <summary>Gives it the keyboard. Returns whether it can have it.</summary>
    public bool Focus() => Found(Page.FocusElement(Id));

    /// <summary>Scrolls what it's in as little as shows it.</summary>
    public void ScrollIntoView() => Found(Page.ScrollToElement(Id));

    /// <summary>Shows the 3D scene <paramref name="markup"/> in it, or none when that's empty.</summary>
    public void SetScene(string markup) => Found(Page.SetElementScene(Id, markup));

    /// <summary>Looks at its scene from <paramref name="eye"/> toward <paramref name="target"/>.</summary>
    public void SetCamera(Vector3 eye, Vector3 target, float fov = 45) =>
        Found(Page.SetElementCamera(Id, eye, target, fov));

    /// <summary>Sets a property of a node of its scene. False when the scene has no such node, or it no such value.</summary>
    public bool SetSceneProperty(string node, string property, string value) =>
        Found(Page.SetSceneProperty(Id, node, property, value));

    /// <summary>Places a node of its scene in its group. False when the scene has no such node.</summary>
    public bool SetSceneTransform(string node, Transform3D transform) =>
        Found(Page.SetSceneTransform(Id, node, transform));

    /// <summary>The name of its scene's node drawn at a place in the page's view, or empty.</summary>
    public string GetSceneNodeAt(Vector2 position) => Page.GetSceneNodeAt(Id, position);

    /// <summary>
    /// Returns <paramref name="did"/>, what a call on it came to. A call that did something found it. Only one that
    /// didn't has to ask the page whether that's because it isn't there, so the usual case is one call into Ruin.
    /// </summary>
    private bool Found(bool did)
    {
        // A handler that `Activate` ran may have removed it, or opened another page, but then it did something.
        if (!did && !Page.HasElement(Id))
        {
            throw new KeyNotFoundException(
                !Page.IsPageLoaded() ? "No page is open"
                : Row is var (list, key) ? $"The list \"{list}\" has no row with the key \"{key}\""
                : $"The page has no element with the id \"{Id}\"");
        }
        return did;
    }
}
