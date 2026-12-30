// Element.cs: an element of a page, as a value: `doc.Element("play").Text = "Go"`. What it can do is mostly in the
// generated Element.g.cs, a member for each of the C API's functions that is an element's own. This has the rest: how
// one is found, compared and counted among its parent's children, and what says why a call can't be made. C# 9 and .NET
// Standard 2.1, so it compiles in Unity too.

using System;
using System.Collections.Generic;
using System.Globalization;

namespace Ruin
{
    /// <summary>
    /// An element of a page, or a piece of text in one: <c>doc.Element("list").Children</c>. It's a page and a number, so it's
    /// free to make, copy and compare, and doesn't keep the element on the page. Once that's removed, <see cref="Exists"/>
    /// is false and everything else throws; its number is never another element's.
    ///
    /// What isn't there is an element too, which <see cref="Exists"/> says: what <c>doc.Element("typo")</c> gives, or the
    /// <see cref="NextSibling"/> of the last one. Asking anything else of it throws, and says what was looked for.
    ///
    /// It goes wherever a node's number does, such as <c>e.node == doc.Element("play")</c> or a call to <c>RuinNative</c>.
    /// </summary>
    public readonly unsafe partial struct Element : IEquatable<Element>
    {
        readonly Document document;
        readonly ulong node;

        /// <summary>What it was looked up by, or the member that gave it: for saying what isn't there.</summary>
        readonly string asked;
        readonly By by;

        /// <summary>What <see cref="asked"/> is.</summary>
        internal enum By : byte
        {
            /// <summary>The member that gave it.</summary>
            Member,

            /// <summary>Its <c>id</c>.</summary>
            Id,

            /// <summary>The key of a row and its list's <c>id</c>, as <see cref="ElementRef.ToString"/> writes them.</summary>
            Row,
        }

        internal Element(Document document, ulong node, string asked, By by)
        {
            this.document = document;
            this.node = node;
            this.asked = asked;
            this.by = by;
        }

        /// <summary>Its number, as the C API has it: <c>RUIN_NO_NODE</c>, 0, for one that wasn't found.</summary>
        public ulong Node => node;

        /// <summary>The page it's in; null for <c>default(Element)</c>.</summary>
        public Document Document => document;

        /// <summary>Whether it was found, and is in its page still. This never throws for one that isn't.</summary>
        public bool Exists
        {
            get
            {
                if (node == RuinNative.RUIN_NO_NODE || document == null)
                {
                    return false;
                }
                bool there = RuinNative.ruin_document_contains(document.Raw, node);
                GC.KeepAlive(document);
                return there;
            }
        }

        /// <summary>
        /// Its <c>id</c>, or null when it has none. <see cref="ClosestId"/> is its own or the nearest one's around it.
        /// </summary>
        public string Id => Attribute("id");

        /// <summary>
        /// The elements directly in it, in order, without the text between them: those there are now, so the page can be changed
        /// while they're gone through.
        /// </summary>
        public Element[] Children => Inside(false);

        /// <summary><see cref="Children"/>, and the pieces of text among them, whose <see cref="Tag"/> is empty.</summary>
        public Element[] ChildNodes => Inside(true);

        Element[] Inside(bool texts)
        {
            var found = new List<Element>();
            for (var at = FirstChild; at.node != RuinNative.RUIN_NO_NODE; at = at.NextSibling)
            {
                if (texts || at.Tag.Length != 0)
                {
                    found.Add(at);
                }
            }
            return found.ToArray();
        }

        /// <summary>
        /// Makes an element <paramref name="tag"/> with <paramref name="attributes"/>, puts it into this one before its child
        /// <paramref name="before"/> (after its last without one), and returns it:
        /// <c>list.AddElement("li", attributes: new[] { ("class", "row") })</c>. Nothing is parsed.
        ///
        /// In C: `ruin_document_create_element`.
        /// </summary>
        public Element AddElement(string tag, Element before = default, (string Name, string Value)[] attributes = null)
        {
            var doc = Ask();
            int count = attributes?.Length ?? 0;
            // Their names and values, end to end, so that one array is pinned.
            var texts = new byte[count * 2][];
            int size = 0;
            for (int i = 0; i < count; i++)
            {
                texts[i * 2] = Utf8.Bytes(attributes[i].Name);
                texts[i * 2 + 1] = Utf8.Bytes(attributes[i].Value);
                size += texts[i * 2].Length + texts[i * 2 + 1].Length;
            }
            var all = new byte[size + 1];
            var attrs = new RuinAttr[count];
            var tagBytes = Utf8.Bytes(tag);
            fixed (byte* t = tagBytes)
            fixed (byte* a = all)
            fixed (RuinAttr* first = attrs)
            {
                int at = 0;
                for (int i = 0; i < texts.Length; i++)
                {
                    texts[i].CopyTo(all, at);
                    var view = Utf8.View(a + at, texts[i]);
                    if (i % 2 == 0)
                    {
                        attrs[i / 2].name = view;
                    }
                    else
                    {
                        attrs[i / 2].value = view;
                    }
                    at += texts[i].Length;
                }
                var r = RuinNative.ruin_document_create_element(
                    doc, node, OrNone(before), Utf8.View(t, tagBytes), first, (nuint)count);
                Answered("ruin_document_create_element");
                return At(r, nameof(AddElement));
            }
        }

        /// <summary>
        /// Parses <paramref name="html"/>, puts what it makes into this element before its child <paramref name="before"/> (after its
        /// last without one), and returns that: the elements and pieces of text that aren't in another of them. What's wrong
        /// with the markup is in the page's <see cref="Ruin.Document.Diagnostics"/>.
        ///
        /// In C: `ruin_document_insert_html`.
        /// </summary>
        public Element[] AddHtml(string html, Element before = default)
        {
            var doc = Raw();
            var bytes = Utf8.Bytes(html);
            ulong first = RuinNative.RUIN_NO_NODE;
            nuint count = 0;
            fixed (byte* p = bytes)
            {
                Worked(
                    RuinNative.ruin_document_insert_html(doc, node, OrNone(before), Utf8.View(p, bytes), &first, 1, &count),
                    "ruin_document_insert_html");
            }
            // They're one after another, so the first leads to the rest.
            var made = new Element[checked((int)count)];
            for (int i = 0; i < made.Length; i++)
            {
                made[i] = i == 0 ? At(first, nameof(AddHtml)) : made[i - 1].NextSibling;
            }
            return made;
        }

        /// <summary>The element's number, for all that takes one.</summary>
        public static implicit operator ulong(Element element) => element.node;

        public static bool operator ==(Element a, Element b) => a.Equals(b);

        public static bool operator !=(Element a, Element b) => !a.Equals(b);

        /// <summary>Whether both are the same element of the same page. All that aren't there are the same.</summary>
        public bool Equals(Element other) =>
            node == other.node && (node == RuinNative.RUIN_NO_NODE || ReferenceEquals(document, other.document));

        public override bool Equals(object other) => other is Element element && Equals(element);

        public override int GetHashCode() => node.GetHashCode();

        /// <summary>Its tag and its <c>id</c>, for a log or a debugger: <c>button#play</c>. It never throws.</summary>
        public override string ToString()
        {
            if (node == RuinNative.RUIN_NO_NODE || document == null)
            {
                return Missing();
            }
            if (document.IsDisposed)
            {
                return "an element of a page that was disposed";
            }
            if (!Exists)
            {
                return "an element that was removed";
            }
            string tag = Tag;
            if (tag.Length == 0)
            {
                return $"\"{Text}\"";
            }
            string id = Id;
            return id == null ? tag : $"{tag}#{id}";
        }

        /// <summary>What to say of one that isn't there.</summary>
        string Missing() =>
            asked == null ? "this is no element"
            : by == By.Id ? $"no element has the id `{asked}`"
            : by == By.Row ? $"there's no {asked}"
            : $"there's no element here: {asked} found none";

        /// <summary>The page, for a call about this element. Throws when this is none.</summary>
        RuinDocument* Raw()
        {
            if (node == RuinNative.RUIN_NO_NODE || document == null)
            {
                throw new RuinException(RuinStatus.ErrorRange, Missing());
            }
            return document.Raw;
        }

        /// <summary>
        /// <see cref="Raw"/>, for a call whose answer may look like a failure: <see cref="Answered"/> says which it was.
        /// </summary>
        RuinDocument* Ask()
        {
            var doc = Raw();
            RuinNative.ruin_clear_last_error();
            return doc;
        }

        /// <summary>Throws when the call since <see cref="Ask"/> failed.</summary>
        void Answered(string call)
        {
            GC.KeepAlive(document);
            if (RuinNative.ruin_last_status() != RuinStatus.Ok)
            {
                throw RuinException.Last(call);
            }
        }

        void Worked(RuinStatus status, string call)
        {
            GC.KeepAlive(document);
            RuinException.Check(status, call);
        }

        bool Changed(RuinChange change, string call)
        {
            GC.KeepAlive(document);
            return RuinException.Check(change, call);
        }

        /// <summary>What member <paramref name="from"/> found.</summary>
        Element At(ulong found, string from) => new Element(document, found, from, By.Member);

        /// <summary>The number of another element in a call, which has to be there and in the same page.</summary>
        ulong Other(Element other)
        {
            other.Raw();
            return OrNone(other);
        }

        /// <summary>
        /// The number of an element that a call can go without. One that was looked up by its name has to be there: a
        /// misspelled one isn't left out in silence.
        /// </summary>
        ulong OrNone(Element other)
        {
            if (other.node == RuinNative.RUIN_NO_NODE)
            {
                return other.by != By.Member ? throw new RuinException(RuinStatus.ErrorRange, other.Missing()) : RuinNative.RUIN_NO_NODE;
            }
            if (!ReferenceEquals(other.document, document))
            {
                throw new ArgumentException($"{other} is an element of another page");
            }
            return other.node;
        }
    }

    /// <summary>
    /// An element by its name, to keep in a field: it's found again when the page was loaded again, or the element was taken away
    /// and made anew.
    ///
    /// <code>
    /// static readonly ElementRef Play = ElementRef.Id("play");
    /// static readonly ElementRef Potion = ElementRef.Row("shop", "potion"); // the row with that key in the list #shop
    ///
    /// Play.In(doc).Text = "Resume";
    /// if (Potion.In(doc).Exists) { … }
    /// </code>
    ///
    /// It remembers which element it found, so finding that again costs little. The page is searched only when that one is
    /// gone or has another name now, and each time while there's none.
    ///
    /// For something that may be any element, keep the <see cref="Element"/>: it's that one alone, and nothing once it's gone.
    /// </summary>
    public sealed unsafe class ElementRef : IEquatable<ElementRef>
    {
        readonly string id;
        readonly string key;
        readonly byte[] idBytes;
        readonly byte[] keyBytes;

        /// <summary>The number of the element it was last.</summary>
        ulong last;

        ElementRef(string id, string key)
        {
            this.id = id;
            this.key = key;
            idBytes = Utf8.Bytes(id);
            keyBytes = key == null ? null : Utf8.Bytes(key);
        }

        /// <summary>The element whose <c>id</c> is <paramref name="id"/>.</summary>
        public static ElementRef Id(string id) => new ElementRef(id ?? throw new ArgumentNullException(nameof(id)), null);

        /// <summary>
        /// The row with <paramref name="key"/> in the list whose <c>id</c> is <paramref name="list"/>: <c>&lt;ul id="shop"&gt;</c>
        /// with <c>&lt;li data-for="item in shop" data-key="item.name"&gt;</c> in it.
        /// </summary>
        public static ElementRef Row(string list, string key) =>
            new ElementRef(
                list ?? throw new ArgumentNullException(nameof(list)), key ?? throw new ArgumentNullException(nameof(key)));

        /// <summary><see cref="Row(string, string)"/>, for a key that's a whole number.</summary>
        public static ElementRef Row(string list, long key) => Row(list, key.ToString(CultureInfo.InvariantCulture));

        /// <summary>
        /// The element in <paramref name="page"/>, to read and change. When there's none, its <see cref="Element.Exists"/> is
        /// false, and all else asked of it throws, naming what was looked for.
        /// </summary>
        public Element In(Document page)
        {
            fixed (byte* i = idBytes, k = keyBytes)
            {
                last = RuinNative.ruin_document_find(page.Raw, Utf8.View(i, idBytes), Utf8.View(k, keyBytes), last);
            }
            GC.KeepAlive(page);
            return key == null
                ? new Element(page, last, id, Element.By.Id)
                : new Element(page, last, last == RuinNative.RUIN_NO_NODE ? ToString() : null, Element.By.Row);
        }

        /// <summary>Whether both name the same.</summary>
        public bool Equals(ElementRef other) => other is not null && id == other.id && key == other.key;

        public override bool Equals(object other) => Equals(other as ElementRef);

        public override int GetHashCode() => HashCode.Combine(id, key);

        public static bool operator ==(ElementRef a, ElementRef b) => a is null ? b is null : a.Equals(b);

        public static bool operator !=(ElementRef a, ElementRef b) => !(a == b);

        /// <summary>What it names, for a log: <c>#play</c>, or <c>row `potion` in the list `shop`</c>.</summary>
        public override string ToString() => key == null ? $"#{id}" : $"row `{key}` in the list `{id}`";
    }

    /// <remarks>
    /// It goes wherever a <c>RuinEvent</c> does. Its text (<see cref="text"/>, <see cref="name"/> and <see cref="id"/>) is the
    /// page's until its next update, so copy what you keep, with <c>ToString()</c>.
    /// </remarks>
    public readonly partial struct PageEvent
    {
        readonly Document document;
        readonly RuinEvent said;

        internal PageEvent(Document document, in RuinEvent said)
        {
            this.document = document;
            this.said = said;
        }

        /// <summary>
        /// The element it happened to, <see cref="node"/>'s. It may have been removed since: ask <see cref="Ruin.Element.Exists"/>.
        /// </summary>
        public Element Element => new Element(document, node, nameof(Element), Ruin.Element.By.Member);

        public static implicit operator RuinEvent(PageEvent e) => e.said;
    }
}
