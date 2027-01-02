// Model.cs: what a page's markup reads (`{{gold}}`, `{{for item in shop}}`) and calls (`{{money(gold)}}`,
// `on:activated="{{buy(item.id)}}"`), given from C#. Over the C API's ruin_model_*, beside Ruin.cs. C# 9 and .NET Standard 2.1, so it compiles in Unity too.

using System;
using System.Collections.Generic;
using System.Globalization;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Text;

namespace Ruin
{
    /// <summary>
    /// A value of a <see cref="Model"/>: text, a number or a bool, each of which becomes one by itself.
    /// </summary>
    public readonly struct ModelValue : IEquatable<ModelValue>
    {
        readonly uint kind;
        readonly double number;
        readonly string text;

        ModelValue(uint kind, double number, string text)
        {
            this.kind = kind;
            this.number = number;
            this.text = text;
        }

        public static implicit operator ModelValue(string text) =>
            new ModelValue(RuinNative.RUIN_VALUE_TEXT, 0, text ?? string.Empty);

        public static implicit operator ModelValue(double number) =>
            new ModelValue(RuinNative.RUIN_VALUE_NUMBER, number, null);

        public static implicit operator ModelValue(bool on) => new ModelValue(RuinNative.RUIN_VALUE_BOOL, on ? 1 : 0, null);

        /// <summary>
        /// <c>RUIN_VALUE_BOOL</c>, <c>RUIN_VALUE_NUMBER</c> or <c>RUIN_VALUE_TEXT</c>. In what a handler or a function is given,
        /// <c>RUIN_VALUE_RECORD</c> is a whole record: see <see cref="IsRecord"/>.
        /// </summary>
        public uint Kind => kind;

        /// <summary>It as a number: true is 1, and neither text nor a record is one.</summary>
        public double Number => kind == RuinNative.RUIN_VALUE_TEXT || IsRecord ? double.NaN : number;

        public bool Boolean => IsRecord || (kind == RuinNative.RUIN_VALUE_TEXT ? !string.IsNullOrEmpty(text) : number != 0);

        /// <summary>
        /// Whether a handler was given a whole record, <c>buy(item)</c>: row <see cref="Row"/> of the list called
        /// <see cref="List"/>, as the page has them, or the record of that name.
        /// </summary>
        public bool IsRecord => kind == RuinNative.RUIN_VALUE_RECORD;

        public string List => IsRecord ? text : null;

        public int Row => IsRecord ? (int)number : -1;

        public override string ToString() => kind switch
        {
            RuinNative.RUIN_VALUE_TEXT => text ?? string.Empty,
            RuinNative.RUIN_VALUE_BOOL => number != 0 ? "true" : "false",
            RuinNative.RUIN_VALUE_RECORD => string.Empty,
            _ => number.ToString(CultureInfo.InvariantCulture),
        };

        public bool Equals(ModelValue other) => kind == other.kind && number.Equals(other.number) && text == other.text;

        public override bool Equals(object other) => other is ModelValue v && Equals(v);

        public override int GetHashCode() => HashCode.Combine(kind, number, text);

        internal string TextOrNull => kind == RuinNative.RUIN_VALUE_TEXT ? text ?? string.Empty : null;

        internal static ModelValue From(RuinModelValue v) => v.kind switch
        {
            RuinNative.RUIN_VALUE_TEXT => v.text.ToString(),
            RuinNative.RUIN_VALUE_BOOL => v.boolean != 0,
            RuinNative.RUIN_VALUE_RECORD => new ModelValue(v.kind, v.number, v.text.ToString()),
            _ => v.number,
        };
    }

    /// <summary>
    /// The values a page's markup reads. Give it every name the page uses, <see cref="Bind"/> once, then set values
    /// whenever they change and <see cref="Flush"/> once a frame, before the document's update. Setting what's already
    /// there changes nothing.
    /// <code>
    /// var model = new Model(doc);
    /// model.Set("gold", 40);
    /// model.SetList("shop", items, ("name", i => i.Name), ("price", i => i.Price));
    /// model.Function("money", 1, args => $"{args[0]} g");
    /// model.Handler("buy", 1, args => Buy(args[0].ToString()));
    /// model.Bind();
    /// </code>
    /// </summary>
    public sealed unsafe partial class Model : IDisposable
    {
        readonly Document document;
        readonly Pack pack = new Pack();
        RuinModel* handle;
        readonly List<GCHandle> functions = new List<GCHandle>();
        readonly Dictionary<(string name, int arguments), Action<ModelValue[]>> handlers =
            new Dictionary<(string name, int arguments), Action<ModelValue[]>>();
        // Kept as long as the program: Ruin has its address.
        static readonly RuinFunction Callback = Answer;
        static readonly IntPtr CallbackPointer = Marshal.GetFunctionPointerForDelegate(Callback);

        public Model(Document document)
        {
            this.document = document;
            handle = RuinNative.ruin_model_new(document.Raw);
            GC.KeepAlive(document);
            if (handle == null)
            {
                throw RuinException.Last("ruin_model_new");
            }
        }

        ~Model() => Free();

        /// <summary>Lets go of the page, which keeps what it shows. Do it before disposing of the document.</summary>
        public void Dispose()
        {
            source?.Stop();
            Free();
            GC.SuppressFinalize(this);
        }

        /// <summary>What gives the model its values by itself (Follow.cs, ByName.cs), or null.</summary>
        abstract class Source
        {
            /// <summary>Gives what changed, before the page shows it.</summary>
            public abstract void Show();

            /// <summary>Takes what was typed and picked.</summary>
            public abstract void TakeTyped();

            /// <summary>Takes what was typed in a field of a record or of a list's item, or in an item that's a plain value.</summary>
            public abstract void TakeEdit(Origin from, ModelValue typed);

            public abstract void Stop();
        }

        Source source;
        /// <summary>Every name the model was given.</summary>
        readonly HashSet<string> given = new HashSet<string>();

        void Free()
        {
            RuinNative.ruin_model_free(handle);
            handle = null;
            foreach (var f in functions)
            {
                f.Free();
            }
            functions.Clear();
        }

        /// <summary>The model for <c>RuinNative</c>'s functions, valid until this object is disposed.</summary>
        public RuinModel* Raw => handle != null ? handle : throw new ObjectDisposedException(nameof(Model));

        /// <summary>Whether <see cref="Bind"/> has read the page.</summary>
        public bool IsBound { get; private set; }

        /// <summary>Names a value, <c>{{name}}</c> in the page, or changes it.</summary>
        public void Set(string name, ModelValue value)
        {
            var model = Raw;
            pack.Clear();
            int at = NameIt(name);
            pack.Value(value);
            fixed (byte* bytes = pack.Bytes)
            fixed (RuinModelValue* values = pack.Values)
            {
                pack.Point(bytes, values, null);
                Check(RuinNative.ruin_model_set(model, pack.View(bytes, at), values[0]), "ruin_model_set");
            }
        }

        /// <summary>A value as it is now: what a user typed, for one a field is bound to.</summary>
        public ModelValue Get(string name)
        {
            var model = Raw;
            pack.Clear();
            int at = pack.Name(name);
            RuinModelValue value;
            fixed (byte* bytes = pack.Bytes)
            {
                Check(RuinNative.ruin_model_get(model, pack.View(bytes, at), &value), "ruin_model_get");
            }
            return ModelValue.From(value);
        }

        /// <summary>
        /// Names a list of records, for <c>{{for item in name}}</c>, or replaces it. Each field has the name markup
        /// reads it by (<c>{{item.price}}</c>) and how it's read from a row.
        /// </summary>
        public void SetList<T>(string name, IReadOnlyList<T> rows, params (string name, Func<T, ModelValue> read)[] fields)
        {
            if (fields.Length == 0)
            {
                throw new ArgumentException("a list of records needs its fields", nameof(fields));
            }
            pack.Clear();
            int at = NameIt(name);
            foreach (var field in fields)
            {
                pack.Field(field.name);
            }
            for (int i = 0; i < rows.Count; i++)
            {
                foreach (var field in fields)
                {
                    pack.Value(field.read(rows[i]));
                }
            }
            SetList(at, rows.Count);
        }

        /// <summary>Names a list of plain values, which markup reads as <c>{{item}}</c>, or replaces it.</summary>
        public void SetList(string name, IReadOnlyList<ModelValue> values)
        {
            pack.Clear();
            int at = NameIt(name);
            for (int i = 0; i < values.Count; i++)
            {
                pack.Value(values[i]);
            }
            SetList(at, values.Count);
        }

        /// <summary>Packs a name that's the model's from now on.</summary>
        int NameIt(string name)
        {
            if (!IsBound)
            {
                given.Add(name);
            }
            return pack.Name(name);
        }

        void SetList(int name, int rows)
        {
            var model = Raw;
            fixed (byte* bytes = pack.Bytes)
            fixed (RuinModelValue* values = pack.Values)
            fixed (RuinStr* fields = pack.Fields)
            {
                pack.Point(bytes, values, fields);
                Check(
                    RuinNative.ruin_model_set_list(
                        model, pack.View(bytes, name), fields, (nuint)pack.FieldCount, values, (nuint)rows),
                    "ruin_model_set_list");
            }
        }

        /// <summary>
        /// Sets one value of a list: a row's <paramref name="field"/>, or the row itself (null) in a list of plain values.
        /// </summary>
        public void SetListValue(string name, int row, string field, ModelValue value)
        {
            var model = Raw;
            pack.Clear();
            int at = pack.Name(name);
            int fieldAt = pack.Name(field ?? string.Empty);
            pack.Value(value);
            fixed (byte* bytes = pack.Bytes)
            fixed (RuinModelValue* values = pack.Values)
            {
                pack.Point(bytes, values, null);
                Check(
                    RuinNative.ruin_model_set_list_value(
                        model, pack.View(bytes, at), checked((nuint)row), pack.View(bytes, fieldAt), values[0]),
                    "ruin_model_set_list_value");
            }
        }

        /// <summary>Names a record, whose fields markup reads as <c>{{name.field}}</c>, or replaces it.</summary>
        public void SetRecord(string name, params (string name, ModelValue value)[] fields)
        {
            var model = Raw;
            pack.Clear();
            int at = NameIt(name);
            foreach (var field in fields)
            {
                pack.Field(field.name);
                pack.Value(field.value);
            }
            fixed (byte* bytes = pack.Bytes)
            fixed (RuinModelValue* values = pack.Values)
            fixed (RuinStr* names = pack.Fields)
            {
                pack.Point(bytes, values, names);
                Check(
                    RuinNative.ruin_model_set_record(
                        model, pack.View(bytes, at), names, values, (nuint)fields.Length),
                    "ruin_model_set_record");
            }
        }

        /// <summary>
        /// Names a function for the page's expressions: <c>{{name(gold)}}</c> shows what it returns for its
        /// <paramref name="arguments"/> arguments. It's called while the page is bound and flushed, and again only when an
        /// argument is different, or after <see cref="FunctionChanged"/>. It changes nothing and doesn't use the model. An
        /// exception shows nothing, and is in <see cref="TakeProblems"/>. Name it before <see cref="Bind"/>. A name can have a
        /// function for each number of arguments.
        /// </summary>
        public void Function(string name, int arguments, Func<ModelValue[], ModelValue> answer) =>
            NameFunction(name, arguments, answer ?? throw new ArgumentNullException(nameof(answer)));

        /// <summary>A function whose array of arguments is the same one each time, so it can't be kept.</summary>
        sealed class Reuses
        {
            readonly Func<ModelValue[], ModelValue> answer;
            /// <summary>Null while it's used.</summary>
            ModelValue[] spare;

            public Reuses(Func<ModelValue[], ModelValue> answer) => this.answer = answer;

            public ModelValue Call(RuinCall* call)
            {
                var args = spare?.Length == (int)call->arg_count ? spare : new ModelValue[(int)call->arg_count];
                spare = null;
                Fill(args, call);
                var value = answer(args);
                spare = args;
                return value;
            }
        }

        /// <summary>Names a function, a <c>Func&lt;ModelValue[], ModelValue></c> or one that <see cref="Reuses"/>.</summary>
        void NameFunction(string name, int arguments, object answer)
        {
            var model = Raw;
            pack.Clear();
            int at = NameIt(name);
            var data = GCHandle.Alloc(answer);
            functions.Add(data);
            fixed (byte* bytes = pack.Bytes)
            {
                Check(
                    RuinNative.ruin_model_function(
                        model, pack.View(bytes, at), checked((nuint)arguments), CallbackPointer,
                        (void*)GCHandle.ToIntPtr(data)),
                    "ruin_model_function");
            }
        }

        /// <summary>Asks a function again at the next flush: it goes by something that isn't an argument.</summary>
        public void FunctionChanged(string name)
        {
            var model = Raw;
            pack.Clear();
            int at = pack.Name(name);
            fixed (byte* bytes = pack.Bytes)
            {
                Check(RuinNative.ruin_model_function_changed(model, pack.View(bytes, at)), "ruin_model_function_changed");
            }
        }

        /// <summary>
        /// Names a handler for the page's events: <c>on:activated="{{name(item.id)}}"</c> calls it, from
        /// <see cref="TakeEvents"/>, with the values of its <paramref name="arguments"/> arguments. It can do anything, set
        /// the model's values included. Name it before <see cref="Bind"/>. A name can have a handler for each number of
        /// arguments.
        /// </summary>
        public void Handler(string name, int arguments, Action<ModelValue[]> handler)
        {
            var model = Raw;
            pack.Clear();
            int at = NameIt(name);
            fixed (byte* bytes = pack.Bytes)
            {
                Check(
                    RuinNative.ruin_model_handler(model, pack.View(bytes, at), checked((nuint)arguments)),
                    "ruin_model_handler");
            }
            handlers[(name, arguments)] = handler ?? throw new ArgumentNullException(nameof(handler));
        }

        /// <summary>
        /// What went wrong in the page's functions and its translator since this was last asked, a line for each with its place in the page.
        /// Empty when nothing did.
        /// </summary>
        public string TakeProblems()
        {
            string problems = RuinNative.ruin_model_take_problems(Raw).ToString();
            GC.KeepAlive(this);
            if (translator != null && translator.Problems.Length > 0)
            {
                problems = problems.Length > 0 ? translator.Problems + problems : translator.Problems.TrimEnd('\n');
                translator.Problems = "";
            }
            return problems;
        }

        [MonoPInvokeCallback(typeof(RuinFunction))]
        static void Answer(RuinCall* call, RuinAnswer* answer, void* data)
        {
            try
            {
                object function = GCHandle.FromIntPtr((IntPtr)data).Target;
                var value = function is Reuses reuses
                    ? reuses.Call(call)
                    : ((Func<ModelValue[], ModelValue>)function)(Arguments(call));
                string text = value.TextOrNull;
                if (text != null)
                {
                    var bytes = Utf8.Bytes(text);
                    fixed (byte* p = bytes)
                    {
                        RuinNative.ruin_answer_text(answer, Utf8.View(p, bytes));
                    }
                    return;
                }
                RuinNative.ruin_answer_set(answer, new RuinModelValue
                {
                    kind = value.Kind,
                    boolean = value.Kind == RuinNative.RUIN_VALUE_BOOL && value.Boolean ? (byte)1 : (byte)0,
                    number = value.Number,
                });
            }
            catch (Exception e)
            {
                // It can't go through Ruin.
                var bytes = Utf8.Bytes($"{e.GetType().Name}: {e.Message}");
                fixed (byte* p = bytes)
                {
                    RuinNative.ruin_answer_fail(answer, Utf8.View(p, bytes));
                }
            }
        }

        static ModelValue[] Arguments(RuinCall* call)
        {
            var args = new ModelValue[(int)call->arg_count];
            Fill(args, call);
            return args;
        }

        static void Fill(ModelValue[] args, RuinCall* call)
        {
            for (int i = 0; i < args.Length; i++)
            {
                args[i] = ModelValue.From(call->args[i]);
            }
        }

        /// <summary>
        /// Reads what the page's markup binds, once every name has its value. Throws when some of it can't be bound, with
        /// each problem and its place in the page: the rest is bound all the same.
        /// </summary>
        public void Bind()
        {
            var model = Raw;
            IsBound = true;
            Check(RuinNative.ruin_model_bind(model, document.Raw, 0), "ruin_model_bind");
            GC.KeepAlive(document);
        }

        /// <summary>Writes what changed to the page: once a frame, before the document's update.</summary>
        public void Flush()
        {
            source?.Show();
            Check(RuinNative.ruin_model_flush(Raw, document.Raw), "ruin_model_flush");
            GC.KeepAlive(document);
        }

        /// <summary>
        /// Takes what was typed and picked this frame into the values that fields are bound to, then calls the handlers
        /// that the frame's events name (<see cref="Handler"/>): once a frame, after its input, before <see cref="Flush"/>.
        /// </summary>
        public void TakeEvents()
        {
            Check(RuinNative.ruin_model_take_events(Raw, document.Raw), "ruin_model_take_events");
            GC.KeepAlive(document);
            if (source != null)
            {
                source.TakeTyped();
                RuinOrigin at;
                RuinModelValue typed;
                // A setter can dispose of this, as a handler can.
                while (handle != null && RuinNative.ruin_model_next_edit(handle, &at, &typed))
                {
                    source.TakeEdit(OriginOf(at, KeyOf(null)), ModelValue.From(typed));
                }
            }
            RuinCall call;
            // A handler can dispose of this.
            while (handle != null && RuinNative.ruin_model_next_call(handle, &call))
            {
                string name = call.name.ToString();
                var args = Arguments(&call);
                if (source != null)
                {
                    origins = Origins(args.Length);
                }
                handlers[(name, args.Length)](args);
            }
            GC.KeepAlive(this);
        }

        /// <summary>Which of the model's values each argument of the handler that's called now is from, for <c>ByName</c>.</summary>
        Origin[] origins;

        struct Origin
        {
            /// <summary>One of <c>RUIN_PART_*</c>, or 0 for what's worked out.</summary>
            public uint Part;
            public string Name, Field;
            public int Row;
            /// <summary>The fields that say which item it is, which the list's <c>data-key</c> reads. Empty without one.</summary>
            public string[] Key;
            /// <summary>The item as the list has it now, once it's found.</summary>
            public object Now;
        }

        Origin[] Origins(int count)
        {
            var all = new Origin[count];
            for (int i = 0; i < count; i++)
            {
                RuinOrigin from;
                if (RuinNative.ruin_model_call_origin(handle, (nuint)i, &from))
                {
                    all[i] = OriginOf(from, KeyOf(i));
                }
            }
            return all;
        }

        static Origin OriginOf(RuinOrigin from, string[] key) =>
            new Origin { Part = from.part, Name = from.name.ToString(), Field = from.field.ToString(), Row = (int)from.row, Key = key };

        /// <summary>The key of the list that an argument is from, or without one, that what was typed goes to.</summary>
        string[] KeyOf(int? argument)
        {
            RuinStr field;
            bool Next(int i, RuinStr* name) => argument is int a
                ? RuinNative.ruin_model_call_key(handle, (nuint)a, (nuint)i, name)
                : RuinNative.ruin_model_edit_key(handle, (nuint)i, name);
            int count = 0;
            while (Next(count, &field))
            {
                count++;
            }
            var key = count == 0 ? Array.Empty<string>() : new string[count];
            for (int i = 0; i < count; i++)
            {
                Next(i, &field);
                key[i] = field.ToString();
            }
            return key;
        }

        /// <summary>Whether a value is <paramref name="known"/>, without making a string of it.</summary>
        bool Is(string name, ModelValue known, out ModelValue now)
        {
            var model = Raw;
            pack.Clear();
            int at = pack.Name(name);
            string text = known.TextOrNull;
            int start = pack.Name(text ?? string.Empty);
            RuinModelValue value;
            bool same;
            fixed (byte* bytes = pack.Bytes)
            {
                Check(RuinNative.ruin_model_get(model, pack.View(bytes, at), &value), "ruin_model_get");
                same = value.kind == known.Kind && (text == null
                    ? ModelValue.From(value).Equals(known)
                    : new ReadOnlySpan<byte>(value.text.ptr, checked((int)value.text.len))
                        .SequenceEqual(new ReadOnlySpan<byte>(bytes + start, pack.Length(start))));
            }
            now = same ? known : ModelValue.From(value);
            return same;
        }

        void Check(RuinStatus status, string call)
        {
            GC.KeepAlive(this);
            RuinException.Check(status, call);
        }

        void Check(RuinChange change, string call)
        {
            GC.KeepAlive(this);
            RuinException.Check(change, call);
        }

        /// <summary>What's a value in markup, and what markup's values are in C#.</summary>
        static class Scalar
        {
            static readonly object True = true, False = false;
            /// <summary>The numbers from 0 that have been asked for: what a page counts and sells is mostly small.</summary>
            static readonly object[] Small = new object[1024];

            static object Boxed(int number) =>
                (uint)number < (uint)Small.Length ? Small[number] ??= number : number;

            public static bool Is(Type type)
            {
                type = Nullable.GetUnderlyingType(type) ?? type;
                return type.IsEnum || Type.GetTypeCode(type) switch
                {
                    TypeCode.Object => false,
                    TypeCode.DateTime => false,
                    TypeCode.DBNull => false,
                    _ => true,
                };
            }

            public static bool IsNumber(Type type)
            {
                type = Nullable.GetUnderlyingType(type) ?? type;
                return Is(type) && !type.IsEnum && type != typeof(string) && type != typeof(bool) && type != typeof(char);
            }

            /// <summary>A property of <paramref name="source"/>, which may be null.</summary>
            public static ModelValue Of(PropertyInfo property, object source) =>
                Of(source == null ? null : property.GetValue(source), property.PropertyType);

            /// <summary>Null is what its <paramref name="type"/> has for nothing: 0, false or no text.</summary>
            public static ModelValue Of(object value, Type type)
            {
                switch (value)
                {
                    case string text:
                        return text;
                    case bool on:
                        return on;
                    case char c:
                        return c.ToString();
                    case Enum e:
                        return e.ToString();
                    case float f:
                        return Shortest(f);
                    case IConvertible number:
                        return number.ToDouble(CultureInfo.InvariantCulture);
                }
                if (type == null || !type.IsValueType || Nullable.GetUnderlyingType(type) != null)
                {
                    return string.Empty;
                }
                return Of(Activator.CreateInstance(type), null);
            }

            /// <summary>Any value as a page shows it: what isn't text, a number or a bool is what it says it is.</summary>
            public static ModelValue Text(object value) =>
                value == null ? string.Empty : Is(value.GetType()) ? Of(value, null) : value.ToString();

            /// <summary>As it's written, 0.1, and not the double nearest to the float, 0.10000000149011612.</summary>
            public static double Shortest(float f) =>
                f == (int)f ? f : double.Parse(f.ToString("R", CultureInfo.InvariantCulture), CultureInfo.InvariantCulture);

            /// <summary>A value as a <paramref name="type"/>, or false where the type doesn't have it.</summary>
            public static bool Read(ModelValue value, Type type, out object read)
            {
                string text = value.TextOrNull;
                if (Nullable.GetUnderlyingType(type) is Type inner)
                {
                    read = null;
                    return text == string.Empty || Read(value, inner, out read);
                }
                read = null;
                if (type == typeof(string) || type == typeof(object))
                {
                    read = value.ToString();
                    return true;
                }
                if (type.IsEnum)
                {
                    return Enum.TryParse(type, value.ToString(), out read) && Enum.IsDefined(type, read);
                }
                if (type == typeof(bool))
                {
                    read = value.Boolean ? True : False;
                    return true;
                }
                if (type == typeof(char))
                {
                    read = text?.Length == 1 ? text[0] : (object)null;
                    return read != null;
                }
                double number = value.Number;
                if (text != null
                    && !double.TryParse(text, NumberStyles.Float, CultureInfo.InvariantCulture, out number))
                {
                    return false;
                }
                // Those most used, without the garbage that Convert makes.
                switch (Type.GetTypeCode(type))
                {
                    case TypeCode.Int32:
                        bool whole = number >= int.MinValue && number <= int.MaxValue && number == (int)number;
                        read = whole ? Boxed((int)number) : null;
                        return whole;
                    case TypeCode.Single:
                        read = (float)number;
                        return true;
                    case TypeCode.Double:
                        read = number;
                        return true;
                }
                try
                {
                    read = Convert.ChangeType(number, type, CultureInfo.InvariantCulture);
                }
                catch (Exception e) when (e is OverflowException || e is InvalidCastException)
                {
                    return false;
                }
                // A whole number's type has no 1.5: it isn't made 2 while someone is typing.
                return type == typeof(float) || type == typeof(double) || type == typeof(decimal)
                    || Convert.ToDouble(read, CultureInfo.InvariantCulture) == number;
            }
        }

        /// <summary>
        /// A call's strings and values, packed into arrays that are kept for the next: handing over a list each frame makes
        /// no garbage once they're big enough.
        /// </summary>
        sealed class Pack
        {
            /// <summary>Every string, one after another, each with a NUL byte after it: never empty.</summary>
            public byte[] Bytes = new byte[256];
            public RuinModelValue[] Values = new RuinModelValue[16];
            public RuinStr[] Fields = new RuinStr[8];
            public int FieldCount;
            int used;
            int valueCount;
            /// <summary>Where each value's text starts, or -1.</summary>
            int[] starts = new int[16];
            int[] fieldStarts = new int[8];

            public void Clear() => used = valueCount = FieldCount = 0;

            /// <summary>Packs a string and returns where it is.</summary>
            public int Name(string text)
            {
                int most = Encoding.UTF8.GetMaxByteCount(text.Length) + 1;
                if (Bytes.Length - used < most)
                {
                    Array.Resize(ref Bytes, Math.Max(Bytes.Length * 2, used + most));
                }
                int start = used;
                used += Encoding.UTF8.GetBytes(text, 0, text.Length, Bytes, used);
                Bytes[used++] = 0;
                return start;
            }

            public void Field(string name)
            {
                if (FieldCount == Fields.Length)
                {
                    Array.Resize(ref Fields, FieldCount * 2);
                    Array.Resize(ref fieldStarts, FieldCount * 2);
                }
                int start = Name(name);
                fieldStarts[FieldCount] = start;
                Fields[FieldCount].len = (nuint)Length(start);
                FieldCount++;
            }

            public void Value(ModelValue value)
            {
                if (valueCount == Values.Length)
                {
                    Array.Resize(ref Values, valueCount * 2);
                    Array.Resize(ref starts, valueCount * 2);
                }
                string text = value.TextOrNull;
                int start = text == null ? -1 : Name(text);
                starts[valueCount] = start;
                Values[valueCount++] = new RuinModelValue
                {
                    kind = value.Kind,
                    boolean = value.Kind == RuinNative.RUIN_VALUE_BOOL && value.Boolean ? (byte)1 : (byte)0,
                    number = value.Kind == RuinNative.RUIN_VALUE_NUMBER ? value.Number : 0,
                    text = new RuinStr { len = text == null ? 0 : (nuint)Length(start) },
                };
            }

            /// <summary>The length of the string packed last, at <paramref name="start"/>.</summary>
            public int Length(int start) => used - 1 - start;

            /// <summary>A string packed by <see cref="Name"/>, in the pinned bytes.</summary>
            public RuinStr View(byte* bytes, int start) =>
                new RuinStr { ptr = bytes + start, len = RuinNative.RUIN_NUL };

            /// <summary>Points the packed values and field names at the pinned bytes, for the call.</summary>
            public void Point(byte* bytes, RuinModelValue* values, RuinStr* fields)
            {
                for (int i = 0; i < valueCount; i++)
                {
                    values[i].text.ptr = starts[i] < 0 ? null : bytes + starts[i];
                }
                for (int i = 0; fields != null && i < FieldCount; i++)
                {
                    fields[i].ptr = bytes + fieldStarts[i];
                }
            }
        }
    }
}
