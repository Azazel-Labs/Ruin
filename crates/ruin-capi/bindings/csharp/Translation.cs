// Translation.cs: a page in the player's language. What its markup asks for by key (`data-t="hold"`, `{{t('coins', ...)}}`) is
// answered from C#, and a tool can list it all for translators.

using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;

namespace Ruin
{
    /// <summary>What a page asks its translator for: see <see cref="Model.Translate"/>.</summary>
    public sealed class Translation
    {
        readonly (string name, ModelValue value)[] args;

        internal Translation(
            string key, string attribute, string source, string plural, (string name, ModelValue value)[] args)
        {
            (Key, Attribute, Source, Plural, this.args) = (key, attribute, source, plural, args);
        }

        public string Key { get; }

        /// <summary>The attribute of the message that's asked for, or null for the message itself.</summary>
        public string Attribute { get; }

        /// <summary>The key, with the attribute after a dot when there's one: <c>search.placeholder</c>.</summary>
        public string Name => Attribute == null ? Key : Key + "." + Attribute;

        /// <summary>
        /// The page's own words, in the language it's written in, with an argument's name in braces where its value goes:
        /// <c>Hold {used} of {size}</c>. Null when the page has none.
        /// </summary>
        public string Source { get; }

        /// <summary>Those for every <c>count</c> but one, or null. <see cref="Source"/> has those for one.</summary>
        public string Plural { get; }

        /// <summary>The values the message is given, in the page's order.</summary>
        public IReadOnlyList<(string name, ModelValue value)> Args => args;

        /// <summary>
        /// <paramref name="words"/> with each argument's value in place of its name in braces: for a translation that's only
        /// text. Braces around anything else stay.
        /// </summary>
        public string Fill(string words)
        {
            var said = new StringBuilder(words.Length);
            int at = 0;
            for (int open; (open = words.IndexOf('{', at)) >= 0;)
            {
                said.Append(words, at, open - at);
                int close = words.IndexOf('}', open);
                string name = close < 0 ? null : words.Substring(open + 1, close - open - 1).Trim();
                int arg = Array.FindIndex(args, a => a.name == name);
                said.Append(arg < 0 ? "{" : args[arg].value.ToString());
                at = arg < 0 ? open + 1 : close + 1;
            }
            return said.Append(words, at, words.Length - at).ToString();
        }

        /// <summary>What's shown when nobody has a translation: the page's own words with their values, or the name.</summary>
        public string Fallback()
        {
            string words = Source;
            if (Plural != null)
            {
                int count = Array.FindIndex(args, a => a.name == "count");
                words = count >= 0 && args[count].value.ToString() == "1" ? Source : Plural;
            }
            return words == null ? Name : Fill(words);
        }
    }

    /// <summary>A message a page's markup asks for, once for each place that does: see <see cref="Model.FindMessages"/>.</summary>
    public readonly unsafe struct Message
    {
        internal Message(in RuinMessage found)
        {
            Key = found.key.ToString();
            Attribute = Model.TextOrNull(found.attribute);
            Source = Model.TextOrNull(found.source);
            Plural = Model.TextOrNull(found.plural);
            string names = found.args.ToString();
            Args = names.Length == 0 ? Array.Empty<string>() : names.Split(',');
            Place = found.place.ToString();
            Node = found.node;
        }

        public string Key { get; }

        /// <summary>As in <see cref="Translation"/>, as are the rest.</summary>
        public string Attribute { get; }

        public string Name => Attribute == null ? Key : Key + "." + Attribute;

        public string Source { get; }

        public string Plural { get; }

        /// <summary>The names of the values it's given.</summary>
        public IReadOnlyList<string> Args { get; }

        /// <summary>Where it is: <c>hud.html:12:5</c>, or empty for markup made as the program runs.</summary>
        public string Place { get; }

        public ulong Node { get; }
    }

    public sealed unsafe partial class Model
    {
        // Kept as long as the program: Ruin has its address.
        static readonly RuinTranslate Translator = Translated;
        static readonly IntPtr TranslatorPointer = Marshal.GetFunctionPointerForDelegate(Translator);

        /// <summary>Who's asked, and what went wrong as they were, a line for each, since that was last taken.</summary>
        sealed class Translates
        {
            public readonly Func<Translation, string> Translate;
            public string Problems = "";

            public Translates(Func<Translation, string> translate) => Translate = translate;
        }

        Translates translator;

        /// <summary>
        /// Has <paramref name="translate"/> answer what the page asks for, or nobody when it's null: with the text to show, or
        /// null where it has none, which shows the page's own words. It's called while the page is bound and flushed, for a
        /// message whose values changed, and for all of them after this or <see cref="LocaleChanged"/>. It doesn't use the
        /// model or the document. An exception shows the page's own words, and is in <see cref="TakeProblems"/>.
        /// <code>
        /// model.Translate(asked => strings.TryGetValue(asked.Name, out var words) ? asked.Fill(words) : null);
        /// </code>
        /// Tell the page which language that is with <see cref="Document.SetLanguage"/>.
        /// </summary>
        public void Translate(Func<Translation, string> translate)
        {
            var model = Raw;
            if (translate == null)
            {
                translator = null;
                Check(RuinNative.ruin_model_set_translator(model, IntPtr.Zero, null), "ruin_model_set_translator");
                return;
            }
            translator = new Translates(translate);
            var data = GCHandle.Alloc(translator);
            functions.Add(data); // Each is let go with the model.
            Check(
                RuinNative.ruin_model_set_translator(model, TranslatorPointer, (void*)GCHandle.ToIntPtr(data)),
                "ruin_model_set_translator");
        }

        /// <summary>Asks for every message again at the next <see cref="Flush"/>: another language was picked.</summary>
        public void LocaleChanged() => Check(RuinNative.ruin_model_locale_changed(Raw), "ruin_model_locale_changed");

        /// <summary>
        /// Every message the page asks a translator for, in the page's order: for a tool that lists them, or to see whether it
        /// asks for any. Ask before <see cref="Bind"/>, which takes them out of the markup. One whose key is worked out as the
        /// page runs, <c>t(kind)</c>, isn't among them.
        /// </summary>
        public Message[] FindMessages()
        {
            var model = Raw;
            nuint count;
            Check(RuinNative.ruin_model_find_messages(model, document.Raw, 0, &count), "ruin_model_find_messages");
            GC.KeepAlive(document);
            var all = new Message[checked((int)count)];
            for (int i = 0; i < all.Length; i++)
            {
                RuinMessage found;
                RuinNative.ruin_model_message_at(model, (nuint)i, &found);
                all[i] = new Message(in found);
            }
            GC.KeepAlive(this);
            return all;
        }

        /// <summary>Whether the page's markup names anything it has to be given first. Ask before <see cref="Bind"/>.</summary>
        internal bool UsesNames()
        {
            nuint count;
            Check(RuinNative.ruin_model_find_uses(Raw, document.Raw, 0, &count), "ruin_model_find_uses");
            GC.KeepAlive(document);
            return count > 0;
        }

        [MonoPInvokeCallback(typeof(RuinTranslate))]
        static bool Translated(RuinTranslation* request, RuinTranslationOutput* output, void* data)
        {
            var translates = (Translates)GCHandle.FromIntPtr((IntPtr)data).Target;
            try
            {
                var args = new (string, ModelValue)[(int)request->arg_count];
                for (int i = 0; i < args.Length; i++)
                {
                    args[i] = (request->args[i].name.ToString(), ModelValue.From(request->args[i].value));
                }
                string said = translates.Translate(new Translation(
                    request->key.ToString(),
                    TextOrNull(request->attribute),
                    TextOrNull(RuinNative.ruin_translation_source(output)),
                    TextOrNull(RuinNative.ruin_translation_plural(output)),
                    args));
                if (said == null)
                {
                    return false;
                }
                byte[] utf8 = Utf8.Bytes(said);
                fixed (byte* bytes = utf8)
                {
                    return RuinNative.ruin_translation_write(output, Utf8.View(bytes, utf8)) == RuinStatus.Ok;
                }
            }
            catch (Exception e)
            {
                // It can't go through Ruin.
                translates.Problems += $"translating `{request->key}` failed: {e.GetType().Name}: {e.Message}\n";
                return false;
            }
        }

        internal static string TextOrNull(RuinStr text) => text.ptr == null ? null : text.ToString();
    }
}
