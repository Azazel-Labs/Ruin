#nullable enable

using Godot;

namespace Ruin;

/// <summary>
/// An element of a <see cref="RuinPage"/>, from <c>page["id"]</c>. It's the page and the <c>id</c>, no more, so it
/// stays good when the page is opened again.
/// </summary>
public sealed record RuinElement(RuinPage Page, string Id)
{
    /// <summary>Whether the page still has it.</summary>
    public bool Exists => Page.HasElement(Id);

    /// <summary>Its text. See <see cref="RuinPage.SetElementText"/> for one with other elements in it.</summary>
    public string Text
    {
        get => Page.GetElementText(Id);
        set => Page.SetElementText(Id, value);
    }

    /// <summary>What it holds, when it's a form control. See <see cref="RuinPage.GetElementValue(string)"/>.</summary>
    public Variant Value
    {
        get => Page.GetElementValue(Id);
        set => Page.SetElementValue(Id, value);
    }

    /// <summary>Whether it's a checkbox or a radio button and checked.</summary>
    public bool Checked
    {
        get => Value is { VariantType: Variant.Type.Bool } value && value.AsBool();
        set => Page.SetElementValue(Id, value);
    }

    /// <summary>Where it was drawn in the last frame, in the page's own coordinates.</summary>
    public Rect2 Rect => Page.GetElementRect(Id);

    /// <summary>Replaces what's in it with <paramref name="html"/>.</summary>
    public void SetHtml(string html) => Page.SetElementHtml(Id, html);

    /// <summary>Adds <paramref name="html"/> after what's in it.</summary>
    public void Append(string html) => Page.AppendElementHtml(Id, html);

    /// <summary>Removes it from the page.</summary>
    public void Remove() => Page.RemoveElement(Id);

    /// <summary>Turns a class on or off.</summary>
    public void SetClass(string name, bool on = true) => Page.SetElementClass(Id, name, on);

    public bool HasClass(string name) => Page.HasElementClass(Id, name);

    /// <summary>An attribute, or null when it hasn't got it.</summary>
    public string? GetAttribute(string name) =>
        Page.HasElementAttribute(Id, name) ? Page.GetElementAttribute(Id, name) : null;

    /// <summary>Sets an attribute, or takes it away when <paramref name="value"/> is null.</summary>
    public void SetAttribute(string name, string? value)
    {
        if (value is null)
        {
            Page.RemoveElementAttribute(Id, name);
        }
        else
        {
            Page.SetElementAttribute(Id, name, value);
        }
    }

    /// <summary>Sets a CSS property of its own, or takes it away when <paramref name="value"/> is empty.</summary>
    public void SetStyle(string property, string value) => Page.SetElementStyle(Id, property, value);

    /// <summary>Clicks it, as a user would. Returns whether that did anything.</summary>
    public bool Activate() => Page.ActivateElement(Id);

    /// <summary>Gives it the keyboard. Returns whether it can have it.</summary>
    public bool Focus() => Page.FocusElement(Id);

    /// <summary>Scrolls what it's in as little as shows it.</summary>
    public void ScrollIntoView() => Page.ScrollToElement(Id);
}
