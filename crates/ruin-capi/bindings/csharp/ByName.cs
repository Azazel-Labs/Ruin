// ByName.cs: a page's model that is an ordinary C# object. The page says which names it uses, and each is looked for in
// the object's class: `{{gold}}` is its `Gold`, and `buy(item)` calls its `Buy`. An extra beside Model.cs, which works
// without it. C# 9 and .NET Standard 2.1, so it compiles in Unity too.

using System;
using System.Collections;
using System.Collections.Concurrent;
using System.Collections.Generic;
using System.Reflection;
using System.Runtime.ExceptionServices;

namespace Ruin
{
    public sealed unsafe partial class Model
    {
        /// <summary>
        /// A model bound to <paramref name="page"/> whose values and handlers are those of <paramref name="game"/>, an object
        /// of yours, by name. There's nothing to register and nothing to tell when a value changes:
        /// <code>
        /// class Shop
        /// {
        ///     public int Gold = 25;                                         // {{gold}}
        ///     public List&lt;Item> Items { get; } = new List&lt;Item>();  // {{for item in items}}, {{item.price}}
        ///     void Buy(Item item) { ... }                                   // on:activated="{{buy(item)}}"
        ///     string Money(int gold) => $"{gold} g";                        // {{money(gold)}}
        /// }
        ///
        /// using var model = Model.Of(page, new Shop());
        /// </code>
        /// Call <see cref="TakeEvents"/> and <see cref="Flush"/> each frame, as with any model. Each flush reads the values
        /// the page uses, and no others, and gives the page those that changed.
        /// <list type="bullet">
        /// <item>A name is a property, a field or a method of its class, public or not, whatever the case: <c>max_health</c>
        /// and <c>maxHealth</c> are both <c>MaxHealth</c>. A list's items are read by their public ones.</item>
        /// <item>What someone types into a field that shows a value (<c>value="{{name}}"</c>) is set on it.</item>
        /// <item>A handler that's given a whole record gets the object itself.</item>
        /// </list>
        /// Where the page names something the class doesn't have, or not like that, it throws, with each such name, its place
        /// in the page and what to write. With a <paramref name="problem"/> it doesn't: that's called for each instead, and
        /// for what goes wrong later, and the rest of the page works. <paramref name="more"/> can name what isn't the
        /// object's. It finds the members by reflection, so a trimmed or IL2CPP build has to keep them (Unity's
        /// <c>RuinPage</c> sees to it).
        /// </summary>
        public static Model Of(Document page, object game, Action<string> problem = null, Action<Model> more = null) =>
            Of(page, game, typeof(object), problem, more);

        /// <param name="end">The class whose own members, and those it inherits, aren't the page's.</param>
        internal static Model Of(Document page, object game, Type end, Action<string> problem, Action<Model> more = null)
        {
            if (game == null)
            {
                throw new ArgumentNullException(nameof(game));
            }
            var model = new Model(page);
            try
            {
                var wrong = new List<string>();
                var named = new ByName(model, game, end, problem ?? wrong.Add);
                model.source = named;
                more?.Invoke(model);
                named.Find();
                named.Show();
                try
                {
                    model.Bind();
                }
                catch (RuinException e)
                {
                    named.Problem(e.Message); // The rest of the page is bound.
                }
                if (wrong.Count > 0)
                {
                    throw new ArgumentException(string.Join("\n", wrong), nameof(game));
                }
                return model;
            }
            catch
            {
                model.Dispose();
                throw;
            }
        }

        /// <summary>Gives a list's rows, or a record's fields when <paramref name="rows"/> is -1.</summary>
        void SetCells(string name, List<string> fields, List<ByName.Cell> cells, int rows)
        {
            var model = Raw;
            pack.Clear();
            int at = pack.Name(name);
            foreach (string field in fields)
            {
                pack.Field(field);
            }
            for (int i = 0; i < cells.Count; i++)
            {
                pack.Value(cells[i].Value);
            }
            if (rows >= 0)
            {
                SetList(at, rows);
                return;
            }
            fixed (byte* bytes = pack.Bytes)
            fixed (RuinModelValue* values = pack.Values)
            fixed (RuinStr* names = pack.Fields)
            {
                pack.Point(bytes, values, names);
                nuint count = cells.Count == 0 ? 0 : (nuint)fields.Count;
                Check(
                    RuinNative.ruin_model_set_record(model, pack.View(bytes, at), names, values, count),
                    "ruin_model_set_record");
            }
        }

        /// <summary>What a page's names are in an object's class.</summary>
        sealed class ByName : Source
        {
            /// <summary>The field of a record that the page reads none of, but hands to a handler.</summary>
            const string Whole = "_";

            const BindingFlags Declared = BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.Instance
                | BindingFlags.Static | BindingFlags.DeclaredOnly;

            readonly Model model;
            readonly object game;
            readonly Type end;
            public readonly Action<string> Problem;
            readonly Dictionary<string, Shown> shown = new Dictionary<string, Shown>();
            /// <summary>The same, in the page's order: going through it makes no garbage.</summary>
            readonly List<Shown> all = new List<Shown>();
            /// <summary>The methods that say what's shown and may read the object, so they're asked again at each flush. A
            /// static one goes by its arguments alone.</summary>
            readonly List<string> asked = new List<string>();
            /// <summary>What was said already.</summary>
            readonly HashSet<string> said = new HashSet<string>();

            public ByName(Model model, object game, Type end, Action<string> problem)
            {
                this.model = model;
                this.game = game;
                this.end = end;
                Problem = problem;
            }

            string Class => game.GetType().Name;

            public override void Show()
            {
                foreach (var s in all)
                {
                    s.Show();
                }
                foreach (string name in asked)
                {
                    model.FunctionChanged(name);
                }
            }

            public override void TakeTyped()
            {
                foreach (var s in all)
                {
                    s.TakeTyped();
                }
            }

            public override void TakeEdit(Origin from, ModelValue typed)
            {
                if (shown.TryGetValue(from.Name, out var s))
                {
                    s.TakeEdit(from, typed);
                }
            }

            public override void Stop()
            {
                all.Clear();
                asked.Clear();
                shown.Clear();
            }

            void Say(string place, string name, string wrong)
            {
                string text = $"{(place.Length > 0 ? place + ": " : "")}`{name}`: {wrong}";
                if (said.Add(text))
                {
                    Problem(text);
                }
            }

            // Finding what the page asks for.

            public void Find()
            {
                var kept = new HashSet<string>(model.given);
                foreach (var use in Uses())
                {
                    if (kept.Contains(use.name))
                    {
                        continue;
                    }
                    if (use.kind == RuinNative.RUIN_USE_FUNCTION || use.kind == RuinNative.RUIN_USE_HANDLER)
                    {
                        FindMethod(use.name, use.arguments, use.kind == RuinNative.RUIN_USE_HANDLER, use.place);
                        continue;
                    }
                    if (!shown.TryGetValue(use.name, out var s))
                    {
                        var member = Member.Find(game.GetType(), end, use.name, false);
                        if (member == null)
                        {
                            Say(use.place, use.name, Missing(use.name));
                        }
                        shown[use.name] = s = new Shown(this, use.name, member);
                        all.Add(s);
                    }
                    s.Used(use.kind, use.field, use.place);
                    if (use.kind == RuinNative.RUIN_USE_EDITED && s.Member != null && !s.Member.CanSet)
                    {
                        Say(use.place, use.name, $"{Class}.{s.Member.Name} can't be set, so what's typed there is lost. Give it a setter");
                    }
                }
            }

            /// <summary>What <c>ruin_model_find_uses</c> finds.</summary>
            List<(uint kind, string name, string field, string place, int arguments)> Uses()
            {
                var found = new List<(uint, string, string, string, int)>();
                var raw = model.Raw;
                nuint count;
                model.Check(
                    RuinNative.ruin_model_find_uses(raw, model.document.Raw, 0, &count), "ruin_model_find_uses");
                RuinUse use;
                for (nuint i = 0; RuinNative.ruin_model_use_at(raw, i, &use); i++)
                {
                    found.Add((use.kind, use.name.ToString(), use.field.ToString(), use.place.ToString(), (int)use.arg_count));
                }
                GC.KeepAlive(model.document);
                return found;
            }

            void FindMethod(string name, int arguments, bool handler, string place)
            {
                MethodInfo other = null;
                for (var type = game.GetType(); type != null && type != end; type = type.BaseType)
                {
                    foreach (var method in type.GetMethods(Declared))
                    {
                        if (!Names.Same(method.Name, name))
                        {
                            continue;
                        }
                        var takes = method.GetParameters();
                        bool fits = arguments <= takes.Length;
                        for (int i = arguments; i < takes.Length; i++)
                        {
                            fits &= takes[i].IsOptional;
                        }
                        if (fits)
                        {
                            object[] spare = null;
                            Name(name, arguments, handler, args =>
                            {
                                // A function is asked for each row of a list in each frame, so its array is kept. It's taken
                                // while it's used, as the method may flush another page that asks it too.
                                var values = spare ?? new object[takes.Length];
                                spare = null;
                                var answer = Call(name, method, takes, args, values, handler);
                                Array.Clear(values, 0, values.Length);
                                spare = values;
                                return answer;
                            });
                            if (!handler && !method.IsStatic && !asked.Contains(name))
                            {
                                asked.Add(name);
                            }
                            return;
                        }
                        other = method;
                    }
                }
                string values = arguments == 1 ? "1 value" : $"{arguments} values";
                Say(place, name + "()", other == null
                    ? Missing(name, arguments, handler)
                    : $"it's given {values} here, and {Written(other)} takes {other.GetParameters().Length}");
                Name(name, arguments, handler, args => string.Empty); // Said once, here.
            }

            void Name(string name, int arguments, bool handler, Func<ModelValue[], ModelValue> call)
            {
                if (handler)
                {
                    model.Handler(name, arguments, args => call(args));
                }
                else
                {
                    model.NameFunction(name, arguments, new Reuses(call));
                }
            }

            string Missing(string name, int arguments = -1, bool handler = false)
            {
                bool method = arguments >= 0;
                string wanted = Names.Pascal(name);
                var known = new List<string>();
                for (var type = game.GetType(); type != null && type != end; type = type.BaseType)
                {
                    foreach (var m in type.GetMembers(Declared))
                    {
                        bool accessor = m is MethodInfo i && i.IsSpecialName;
                        if (method ? m is MethodInfo && !accessor : m is PropertyInfo || m is FieldInfo)
                        {
                            known.Add(m.Name);
                        }
                    }
                }
                string has = $"{Class} has no {(method ? "method " : "")}{wanted}";
                if (Names.Closest(name, known) is string close)
                {
                    return $"{has}. Did you mean {close}?";
                }
                if (!method && end != typeof(object) && Member.Find(end, typeof(object), name, false) != null)
                {
                    return $"{wanted} is {end.Name}'s, not one of {Class}'s own. Call the page's something else";
                }
                if (!method)
                {
                    return $"{has}. It would be: public int {wanted};";
                }
                var takes = new List<string>();
                for (int i = 0; i < arguments; i++)
                {
                    takes.Add($"int {(char)('a' + i)}");
                }
                return $"{has}. It would be: {(handler ? "void" : "string")} {wanted}({string.Join(", ", takes)}) {{ }}";
            }

            string Written(MethodInfo method)
            {
                var takes = Array.ConvertAll(method.GetParameters(), p => $"{Names.Of(p.ParameterType)} {p.Name}");
                return $"{Class}.{method.Name}({string.Join(", ", takes)})";
            }

            // Calling its methods.

            ModelValue Call(string name, MethodInfo method, ParameterInfo[] takes, ModelValue[] args, object[] values, bool handler)
            {
                var from = handler ? model.origins : null;
                for (int i = 0; i < takes.Length; i++)
                {
                    if (i >= args.Length)
                    {
                        values[i] = takes[i].DefaultValue;
                    }
                    else if (from != null && IsGone(ref from[i], ref args[i]))
                    {
                        return string.Empty;
                    }
                    else if (!Read(args[i], from?[i] ?? default, takes[i].ParameterType, out values[i]))
                    {
                        string what = args[i].IsRecord ? values[i]?.GetType().Name ?? "a record" : $"\"{args[i]}\"";
                        string row = args[i].IsRecord && Scalar.IsNumber(takes[i].ParameterType)
                            ? ". For its row, name it, {{for item, row in items}}, and give it row"
                            : "";
                        Say("", name + "()", $"was given {what}, and {Written(method)} takes a {Names.Of(takes[i].ParameterType)}{row}");
                        return string.Empty;
                    }
                }
                try
                {
                    return Scalar.Text(method.Invoke(game, values));
                }
                catch (TargetInvocationException e) when (e.InnerException != null)
                {
                    ExceptionDispatchInfo.Capture(e.InnerException).Throw();
                    throw;
                }
            }

            /// <summary>
            /// Finds the item that was pressed in the list as it is now: the game may have changed it since the page was drawn. A
            /// row's number, <c>row</c> in <c>item, row in items</c>, becomes the one it has now. True when it's gone, so there's
            /// nothing to do to it.
            /// </summary>
            bool IsGone(ref Origin from, ref ModelValue value)
            {
                bool row = from.Part == RuinNative.RUIN_PART_ROW, field = from.Part == RuinNative.RUIN_PART_FIELD;
                if (!row && !field && from.Part != RuinNative.RUIN_PART_ITEM || !shown.TryGetValue(from.Name, out var s))
                {
                    return false;
                }
                // A plain value is itself, wherever it came from.
                if (!row && !value.IsRecord && !(field && s.Object(from.Row, from.Field) is object own && !Scalar.Is(own.GetType())))
                {
                    return false;
                }
                int now = s.RowNow(from.Row, from.Key, out from.Now);
                if (row)
                {
                    value = now;
                }
                return now < 0;
            }

            /// <summary>What the page gave as a <paramref name="type"/>: for a record, the object it shows.</summary>
            bool Read(ModelValue value, Origin from, Type type, out object read)
            {
                read = null;
                Shown s;
                bool part = from.Part == RuinNative.RUIN_PART_FIELD || from.Part == RuinNative.RUIN_PART_VALUE;
                if (value.IsRecord)
                {
                    read = from.Now ?? (shown.TryGetValue(value.List, out s) ? s.Object(value.Row) : null);
                }
                else if (part && shown.TryGetValue(from.Name, out s)
                    && (from.Now == null ? s.Object(from.Row, from.Field) : Shown.At(from.Now, from.Field)) is object own
                    && !Scalar.Is(own.GetType()))
                {
                    read = own;
                }
                else if (part && !type.IsValueType && !Scalar.Is(type) && value.Equals(Scalar.Text(null)))
                {
                    // An item's field that has none, `look(item.inner)`, is none to the method too.
                    return true;
                }
                else
                {
                    return Scalar.Read(value, type, out read);
                }
                return read == null ? !type.IsValueType : type.IsInstanceOfType(read);
            }

            /// <summary>A value the page has, and what it was made from.</summary>
            public struct Cell
            {
                public ModelValue Value;
                object from;
                bool read, lost;

                /// <summary>Whether <paramref name="now"/> is another value than it was, which it becomes.</summary>
                public bool Becomes(object now)
                {
                    // What can say something else and still be the same object is asked each time.
                    bool fixedValue = now == null || Scalar.Is(now.GetType());
                    if (read && !lost && fixedValue && Equals(now, from))
                    {
                        return false;
                    }
                    var value = Scalar.Text(now);
                    bool changed = !read || !value.Equals(Value);
                    read = true;
                    lost = false;
                    from = now;
                    Value = value;
                    return changed;
                }

                /// <summary>What someone typed, which the page shows and the game doesn't have.</summary>
                public void IsTyped(ModelValue typed)
                {
                    Value = typed;
                    from = null;
                    read = true;
                    lost = true;
                }
            }

            /// <summary>One name of the page's: a plain value, a record's fields, or a list's.</summary>
            sealed class Shown
            {
                enum Kind
                {
                    Value,
                    Record,
                    List,
                }

                readonly ByName of;
                readonly string name;
                /// <summary>Null where the class has none: the page shows nothing there.</summary>
                public readonly Member Member;
                Kind kind;
                bool edited, listed, given, failed;
                /// <summary>What a field shows, or was typed into it.</summary>
                ModelValue known;
                readonly List<string> fields = new List<string>();
                readonly List<string> places = new List<string>();
                /// <summary>Each record's fields after another's.</summary>
                readonly List<Cell> cells = new List<Cell>();
                readonly List<object> records = new List<object>();
                readonly List<int> changed = new List<int>();
                /// <summary>The fields of the last type of record: a list's are nearly always of one.</summary>
                Type type;
                Member[] members;

                public Shown(ByName of, string name, Member member)
                {
                    this.of = of;
                    this.name = name;
                    Member = member;
                    if (member != null && member.Type != typeof(string) && typeof(IEnumerable).IsAssignableFrom(member.Type))
                    {
                        kind = Kind.List;
                    }
                }

                public void Used(uint use, string field, string place)
                {
                    edited |= use == RuinNative.RUIN_USE_EDITED;
                    if (use == RuinNative.RUIN_USE_LIST || use == RuinNative.RUIN_USE_ITEM || use == RuinNative.RUIN_USE_ITEM_FIELD)
                    {
                        if (!listed && fields.IndexOf("length") is int at && at >= 0)
                        {
                            // Asked before the page said that it's a list: it's how many it has, and no field of an item.
                            fields.RemoveAt(at);
                            places.RemoveAt(at);
                        }
                        kind = Kind.List;
                        listed = true;
                    }
                    // A dictionary is a list of its entries to `{{for …}}`, and otherwise a record: `prices.lamp`.
                    else if (use == RuinNative.RUIN_USE_FIELD
                        && (kind == Kind.Value || !listed && Member != null && typeof(IDictionary).IsAssignableFrom(Member.Type)))
                    {
                        kind = Kind.Record;
                    }
                    if (use == RuinNative.RUIN_USE_FIELD && kind == Kind.List && field == "length")
                    {
                        return; // How many it has, which the page counts itself.
                    }
                    if (field.Length > 0 && !fields.Contains(field))
                    {
                        fields.Add(field);
                        places.Add(place);
                    }
                }

                public object Object(int row) => row >= 0 && row < records.Count ? records[row] : null;

                /// <summary>The game's own at a field of a row, or for a value that's no list, of that.</summary>
                public object Object(int row, string field)
                {
                    return At(kind == Kind.Value ? Now() : Object(row), field);
                }

                /// <summary>What a dictionary has for a key, or for <c>length</c>, unless it has that key, how many it has.</summary>
                static object Held(IDictionary d, string key) => Has(d, key) ? d[key] : key == "length" ? d.Count : (object)null;

                static bool Counts(IDictionary d, string key) => key == "length" && !Has(d, key);

                /// <summary>
                /// Whether it has an entry of that name. One whose keys are numbers, say, isn't asked: an ImmutableDictionary throws.
                /// </summary>
                static bool Has(IDictionary d, string key) => named.GetOrAdd(d.GetType(), KeyedByText) && d.Contains(key);

                static readonly ConcurrentDictionary<Type, bool> named = new ConcurrentDictionary<Type, bool>();

                static bool KeyedByText(Type type)
                {
                    bool any = false;
                    foreach (var i in type.GetInterfaces())
                    {
                        if (i.IsGenericType && i.GetGenericTypeDefinition() == typeof(IDictionary<,>))
                        {
                            if (i.GetGenericArguments()[0].IsAssignableFrom(typeof(string)))
                            {
                                return true;
                            }
                            any = true;
                        }
                    }
                    return !any;
                }

                public static object At(object own, string field)
                {
                    return own == null || field.Length == 0 ? own : own is IDictionary d ? Held(d, field) : Member.Find(own.GetType(), field)?.Get(own);
                }

                /// <summary>
                /// Where what was drawn as row <paramref name="row"/> is in the list now, or -1, and what's there. The fields in
                /// <paramref name="key"/> alone say which it is. Without any, it's the object itself, or in a list that's made anew
                /// each time, one that shows the same.
                /// </summary>
                public int RowNow(int row, string[] key, out object record)
                {
                    var now = new List<object>();
                    int at = RowNow(row, key, now);
                    record = at < 0 ? null : now[at];
                    return at;
                }

                int RowNow(int row, string[] key, List<object> now)
                {
                    if (!(Now() is IEnumerable list) || row < 0 || row >= records.Count)
                    {
                        return -1;
                    }
                    foreach (object r in list)
                    {
                        now.Add(r);
                    }
                    bool objects = records[row] != null && !records[row].GetType().IsValueType && !(records[row] is string);
                    // One that's worked out from a whole object says no more than that it's the same one.
                    int[] by = Array.ConvertAll(key, f => f.Length > 0 ? fields.IndexOf(f) : objects || fields.Count > 0 ? -1 : 0);
                    bool whole = Array.IndexOf(by, -1) >= 0;
                    if (by.Length > 0 && !whole)
                    {
                        return Nearest(now.Count, row, i => Alike(now[i], row, by) == by.Length);
                    }
                    int at;
                    if (objects)
                    {
                        at = Nearest(now.Count, row, i => ReferenceEquals(now[i], records[row]));
                        // When the list has others that were drawn, one that looks like it is another.
                        if (at >= 0 || now.Exists(n => n != null && records.Exists(r => ReferenceEquals(r, n))))
                        {
                            return at;
                        }
                    }
                    at = Nearest(now.Count, row, i => Alike(now[i], row) == Width);
                    if (at >= 0 || whole)
                    {
                        return at;
                    }
                    // It changed where it is, unless what's there now is another.
                    if (row >= now.Count)
                    {
                        return -1;
                    }
                    for (int i = 0; i < records.Count; i++)
                    {
                        if (Alike(now[row], i) == Width)
                        {
                            return -1;
                        }
                    }
                    // A cheaper lamp is still that lamp, and a bell isn't.
                    return Width == 1 && !objects || Alike(now[row], row) * 2 >= Width ? row : -1;
                }

                int Width => Math.Max(fields.Count, 1);

                /// <summary>
                /// How many of what the page shows of row <paramref name="row"/> is so of <paramref name="record"/> too, of the
                /// fields <paramref name="only"/> if they're given.
                /// </summary>
                int Alike(object record, int row, int[] only = null)
                {
                    if (record != null && record.GetType() != type)
                    {
                        FindFields(record, false);
                    }
                    int same = 0;
                    for (int i = 0; i < (only?.Length ?? Width); i++)
                    {
                        int f = only?[i] ?? i;
                        same += Scalar.Text(Read(record, f)).Equals(cells[row * Width + f].Value) ? 1 : 0;
                    }
                    return same;
                }

                static int Nearest(int count, int row, Predicate<int> isIt)
                {
                    for (int by = 0; by <= Math.Max(row, count); by++)
                    {
                        if (row - by >= 0 && row - by < count && isIt(row - by))
                        {
                            return row - by;
                        }
                        if (row + by < count && isIt(row + by))
                        {
                            return row + by;
                        }
                    }
                    return -1;
                }

                /// <summary>Reads it, and gives the page what changed.</summary>
                public void Show()
                {
                    object now = Now();
                    changed.Clear();
                    int cell = 0;
                    switch (kind)
                    {
                        case Kind.Value:
                            Keep(ref cell, now);
                            if (changed.Count > 0 || !given)
                            {
                                known = cells[0].Value;
                                of.model.Set(name, known);
                            }
                            break;
                        case Kind.Record:
                            bool was = records.Count > 0 && records[0] != null;
                            Row(0, now, ref cell);
                            if (changed.Count > 0 || !given || was != (now != null))
                            {
                                of.model.SetCells(name, fields, now == null ? None : cells, -1);
                            }
                            break;
                        case Kind.List:
                            bool all = Rows(now as IEnumerable) || !given || changed.Count > records.Count / 2 + 1;
                            if (all)
                            {
                                of.model.SetCells(name, fields, cells, records.Count);
                                break;
                            }
                            int width = Math.Max(fields.Count, 1);
                            foreach (int c in changed)
                            {
                                string field = fields.Count == 0 ? null : fields[c % width];
                                of.model.SetListValue(name, c / width, field, cells[c].Value);
                            }
                            break;
                    }
                    given = true;
                }

                static readonly List<Cell> None = new List<Cell>();

                object Now()
                {
                    if (Member == null)
                    {
                        return null;
                    }
                    try
                    {
                        object now = Member.Get(of.game);
                        failed = false;
                        return now;
                    }
                    catch (Exception e)
                    {
                        if (!failed)
                        {
                            failed = true;
                            of.Say("", name, $"reading {of.Class}.{Member.Name} failed: {e.GetType().Name}: {e.Message}");
                        }
                        return null;
                    }
                }

                /// <summary>Sets what someone typed. What the class makes of it is on the page at the next flush.</summary>
                public void TakeTyped()
                {
                    if (!edited || kind != Kind.Value || Member == null || !Member.CanSet || of.model.Is(name, known, out var typed))
                    {
                        return;
                    }
                    known = typed;
                    if (!Scalar.Read(typed, Member.Type, out object value))
                    {
                        return; // Half of a number, say: the field keeps it, and the class what it had.
                    }
                    Member.Set(of.game, value);
                    // So the page is given it only if the class made something else of it: 1.50 isn't made 1.5 while it's typed.
                    var cell = cells[0];
                    cell.Becomes(value);
                    cells[0] = cell;
                }

                /// <summary>
                /// Sets what someone typed in a field of a record or of a list's item, or in an item that's a plain value: in the
                /// item that it was typed in, wherever the game has that by now.
                /// </summary>
                public void TakeEdit(Origin from, ModelValue typed)
                {
                    int f = fields.Count == 0 ? 0 : fields.IndexOf(from.Field);
                    int at = from.Row * Width + f;
                    if (Member == null || kind == Kind.Value || f < 0 || at >= cells.Count)
                    {
                        return;
                    }
                    object own = Now(), record = own, value = null;
                    int row = 0;
                    bool took;
                    string wrong = null;
                    if (kind == Kind.List && (row = RowNow(from.Row, from.Key, out record)) < 0)
                    {
                        // The game has taken it from its list since it was drawn, and the page does at the next flush.
                        took = false;
                    }
                    else if (kind == Kind.Record)
                    {
                        took = Put(ref record, f, Member.CanSet, typed, out value, ref wrong);
                        if (took && record.GetType().IsValueType)
                        {
                            Member.Set(of.game, record);
                        }
                    }
                    else if (own is IDictionary entries)
                    {
                        took = PutEntry(entries, record, f, typed, out value, ref wrong);
                    }
                    else
                    {
                        // What's worked out each time is a list of its own, and a struct in it a copy.
                        var list = own as IList;
                        bool keeps = list != null && !list.IsReadOnly && ReferenceEquals(Now(), own);
                        took = Put(ref record, f, keeps, typed, out value, ref wrong);
                        if (took && keeps && (fields.Count == 0 || record.GetType().IsValueType))
                        {
                            list[row] = record;
                        }
                    }
                    if (wrong != null)
                    {
                        string field = fields.Count == 0 ? "" : fields[f];
                        of.Say(fields.Count == 0 ? "" : places[f], field.Length == 0 ? name : name + "." + field, wrong);
                    }
                    var cell = cells[at];
                    if (took)
                    {
                        // As in `TakeTyped`.
                        cell.Becomes(value);
                        if (record != null && record.GetType().IsValueType)
                        {
                            records[from.Row] = record;
                        }
                    }
                    else if (kind == Kind.List && row < 0)
                    {
                        cell.IsTyped(typed);
                    }
                    cells[at] = cell;
                }

                /// <summary>
                /// Sets field <paramref name="f"/> of a record, or what's a plain value itself. <paramref name="keeps"/> is
                /// whether what has the record keeps another in its place, which a struct and a plain value need. False for what's
                /// no value of its type, half of a number, and where it can't be set, which <paramref name="wrong"/> then says.
                /// </summary>
                bool Put(ref object record, int f, bool keeps, ModelValue typed, out object value, ref string wrong)
                {
                    value = null;
                    if (fields.Count == 0)
                    {
                        if (!keeps)
                        {
                            wrong = $"an item of {name} can't be set, so what's typed there is lost";
                            return false;
                        }
                        if (!Scalar.Read(typed, record?.GetType() ?? typeof(string), out value))
                        {
                            return false;
                        }
                        record = value;
                        return true;
                    }
                    if (record is IDictionary d)
                    {
                        if (Counts(d, fields[f]))
                        {
                            wrong = "how many a dictionary has can't be set, so what's typed there is lost";
                            return false;
                        }
                        if (d.IsReadOnly)
                        {
                            wrong = ReadOnly;
                            return false;
                        }
                        if (!named.GetOrAdd(d.GetType(), KeyedByText))
                        {
                            wrong = "the dictionary's keys aren't text, so what's typed there is lost";
                            return false;
                        }
                        if (!Scalar.Read(typed, HeldIn(d, fields[f]), out value))
                        {
                            return false;
                        }
                        d[fields[f]] = value;
                        return true;
                    }
                    var member = record == null ? null : Member.Find(record.GetType(), fields[f]);
                    return member != null && Put(record, member, keeps, typed, out value, ref wrong);
                }

                static bool Put(object record, Member member, bool keeps, ModelValue typed, out object value, ref string wrong)
                {
                    value = null;
                    if (member.Stuck(keeps) is Member stuck)
                    {
                        wrong = stuck.CanSet
                            ? $"{stuck.Owner.Name} is a struct, and this is a copy of it, so what's typed there is lost. Make it a class"
                            : $"{stuck.Owner.Name}.{stuck.Name} can't be set, so what's typed there is lost. Give it a setter";
                        return false;
                    }
                    return Scalar.Read(typed, member.Type, out value) && member.Put(record, value);
                }

                const string ReadOnly = "the dictionary is read-only, so what's typed there is lost";

                /// <summary>Sets what a dictionary has for a key, or a field of it: the entries it gives out are copies.</summary>
                bool PutEntry(IDictionary entries, object entry, int f, ModelValue typed, out object value, ref string wrong)
                {
                    value = null;
                    string path = fields.Count == 0 ? "" : fields[f];
                    int dot = path.IndexOf('.');
                    string first = dot < 0 ? path : path.Substring(0, dot);
                    if (!Names.Same(first, "value"))
                    {
                        wrong = "a dictionary's key can't be set, so what's typed there is lost";
                        return false;
                    }
                    object key = Member.Find(entry.GetType(), "key").Get(entry);
                    if (dot < 0)
                    {
                        if (entries.IsReadOnly)
                        {
                            wrong = ReadOnly;
                            return false;
                        }
                        if (!Scalar.Read(typed, HeldIn(entries, key), out value))
                        {
                            return false;
                        }
                        entries[key] = value;
                        return true;
                    }
                    object held = entries[key];
                    var member = held == null ? null : Member.Find(held.GetType(), path.Substring(dot + 1));
                    if (member == null || !Put(held, member, !entries.IsReadOnly, typed, out value, ref wrong))
                    {
                        return false;
                    }
                    if (held.GetType().IsValueType)
                    {
                        entries[key] = held;
                    }
                    return true;
                }

                /// <summary>The type of what a dictionary has for a key.</summary>
                static Type HeldIn(IDictionary entries, object key)
                {
                    foreach (var i in entries.GetType().GetInterfaces())
                    {
                        if (i.IsGenericType && i.GetGenericTypeDefinition() == typeof(IDictionary<,>)
                            && i.GetGenericArguments()[1] is Type type && type != typeof(object))
                        {
                            return type;
                        }
                    }
                    return entries[key]?.GetType() ?? typeof(string);
                }

                /// <summary>Reads the rows, and says whether there are more or fewer. What else changed is in <c>changed</c>.</summary>
                bool Rows(IEnumerable list)
                {
                    int before = records.Count, count = 0, cell = 0;
                    if (list is IList rows)
                    {
                        for (; count < rows.Count; count++)
                        {
                            Row(count, rows[count], ref cell);
                        }
                    }
                    else if (list != null)
                    {
                        foreach (object row in list)
                        {
                            Row(count++, row, ref cell);
                        }
                    }
                    if (count < records.Count)
                    {
                        records.RemoveRange(count, records.Count - count);
                        cells.RemoveRange(cell, cells.Count - cell);
                    }
                    return count != before;
                }

                void Row(int i, object record, ref int cell)
                {
                    if (i == records.Count)
                    {
                        records.Add(record);
                    }
                    else
                    {
                        records[i] = record;
                    }
                    if (record != null && record.GetType() != type)
                    {
                        FindFields(record, i == 0);
                    }
                    if (fields.Count == 0)
                    {
                        Keep(ref cell, record);
                        return;
                    }
                    for (int f = 0; f < fields.Count; f++)
                    {
                        Keep(ref cell, Read(record, f));
                    }
                }

                /// <summary>Field <paramref name="f"/> of a record, or a plain value itself.</summary>
                object Read(object record, int f) =>
                    record == null || fields.Count == 0 ? record
                    : record is IDictionary d ? Held(d, fields[f])
                    : members[f]?.Get(record);

                void Keep(ref int at, object now)
                {
                    if (at == cells.Count)
                    {
                        cells.Add(default);
                    }
                    var cell = cells[at];
                    if (cell.Becomes(now))
                    {
                        changed.Add(at);
                    }
                    cells[at++] = cell;
                }

                /// <param name="first">Whether it's the first one shown, whose kind says what the rest are.</param>
                void FindFields(object record, bool first)
                {
                    type = record.GetType();
                    bool plain = Scalar.Is(type);
                    if (fields.Count == 0 && !plain && (first || !given))
                    {
                        // Markup reads nothing of it, and gives it to a handler: as a record it says which it is.
                        fields.Add(Whole);
                        places.Add("");
                        given = false; // The page has it as a list of plain values, if at all.
                    }
                    members = new Member[fields.Count];
                    if (plain)
                    {
                        for (int f = 0; f < members.Length; f++)
                        {
                            if (fields[f] != Whole)
                            {
                                of.Say(places[f], "." + fields[f], $"an item of {name} is {Names.Of(type)}, which has no fields");
                            }
                        }
                        return;
                    }
                    if (record is IDictionary)
                    {
                        return;
                    }
                    for (int f = 0; f < members.Length; f++)
                    {
                        string field = fields[f];
                        members[f] = Member.Find(type, field);
                        if (members[f] == null && field != Whole)
                        {
                            of.Say(places[f], "." + field, MissingField(type, field));
                        }
                    }
                }

                static string MissingField(Type type, string field)
                {
                    // Of `value.price`, the first that isn't there.
                    for (int dot; (dot = field.IndexOf('.')) >= 0; field = field.Substring(dot + 1))
                    {
                        if (!(Member.Find(type, field.Substring(0, dot)) is Member outer))
                        {
                            field = field.Substring(0, dot);
                            break;
                        }
                        type = outer.Type;
                    }
                    if (type.FullName.StartsWith("System.ValueTuple`", StringComparison.Ordinal))
                    {
                        return "C# forgets the names in a tuple. Make it a class: class Item { public string Name; public int Price; }";
                    }
                    var known = new List<string>();
                    foreach (var m in type.GetMembers(BindingFlags.Public | BindingFlags.Instance))
                    {
                        if (m is PropertyInfo || m is FieldInfo)
                        {
                            known.Add(m.Name);
                        }
                    }
                    return Names.Closest(field, known) is string close
                        ? $"{type.Name} has no {Names.Pascal(field)}. Did you mean {close}?"
                        : $"{type.Name} has no public {Names.Pascal(field)}";
                }
            }

            /// <summary>A property or a field.</summary>
            sealed class Member
            {
                readonly PropertyInfo property;
                readonly FieldInfo field;
                /// <summary>For a field of a field, <c>value.price</c>, the first.</summary>
                Member outer;

                Member(PropertyInfo property, FieldInfo field)
                {
                    this.property = property;
                    this.field = field;
                }

                public string Name => property != null ? property.Name : field.Name;

                public Type Type => property != null ? property.PropertyType : field.FieldType;

                public bool CanSet => property != null ? property.SetMethod != null : !field.IsInitOnly && !field.IsLiteral;

                public object Get(object of)
                {
                    if (outer != null && (of = outer.Get(of)) == null)
                    {
                        return null;
                    }
                    if (property == null)
                    {
                        return field.GetValue(of);
                    }
                    try
                    {
                        return property.GetValue(of);
                    }
                    catch (TargetInvocationException e) when (e.InnerException != null)
                    {
                        ExceptionDispatchInfo.Capture(e.InnerException).Throw();
                        throw;
                    }
                }

                public void Set(object of, object value)
                {
                    if (property == null)
                    {
                        field.SetValue(of, value);
                        return;
                    }
                    try
                    {
                        property.SetValue(of, value);
                    }
                    catch (TargetInvocationException e) when (e.InnerException != null)
                    {
                        ExceptionDispatchInfo.Capture(e.InnerException).Throw();
                    }
                }

                /// <summary>What it's a member of.</summary>
                public Type Owner => (property ?? (MemberInfo)field).DeclaringType;

                /// <summary>
                /// The first member on the way to this one that what's set in it is lost at, or null. <paramref name="keeps"/> is
                /// whether what has the record keeps a changed copy of it, if it's a struct.
                /// </summary>
                public Member Stuck(bool keeps)
                {
                    if (!CanSet)
                    {
                        return this;
                    }
                    return !Owner.IsValueType ? null : outer != null ? outer.Stuck(keeps) : keeps ? null : this;
                }

                /// <summary>Sets it in a record, through the one that it's a field of. False when there's none.</summary>
                public bool Put(object record, object value)
                {
                    object of = outer == null ? record : outer.Get(record);
                    if (of == null)
                    {
                        return false;
                    }
                    Set(of, value);
                    return outer == null || !of.GetType().IsValueType || outer.Put(record, of);
                }

                /// <summary>A public one of a record's, or of one of those: <c>price</c>, or <c>value.price</c>.</summary>
                public static Member Find(Type type, string path)
                {
                    Member outer = null;
                    foreach (string name in path.Split('.'))
                    {
                        var member = Find(outer?.Type ?? type, typeof(object), name, true);
                        if (member == null)
                        {
                            return null;
                        }
                        member.outer = outer;
                        outer = member;
                    }
                    return outer;
                }

                /// <summary>
                /// The property called <paramref name="name"/>, or else the field, of <paramref name="type"/> or what it
                /// inherits under <paramref name="end"/>.
                /// </summary>
                public static Member Find(Type type, Type end, string name, bool publicOnly)
                {
                    var flags = publicOnly ? Declared & ~BindingFlags.NonPublic : Declared;
                    for (var t = type; t != null && t != end; t = t.BaseType)
                    {
                        foreach (var p in t.GetProperties(flags))
                        {
                            if (p.GetMethod != null && p.GetIndexParameters().Length == 0 && Names.Same(p.Name, name))
                            {
                                return new Member(p, null);
                            }
                        }
                    }
                    for (var t = type; t != null && t != end; t = t.BaseType)
                    {
                        foreach (var f in t.GetFields(flags))
                        {
                            if (Names.Same(f.Name, name))
                            {
                                return new Member(null, f);
                            }
                        }
                    }
                    return null;
                }
            }

            /// <summary>Names in markup and in C#: <c>max_health</c> and <c>maxHealth</c> are both <c>MaxHealth</c>.</summary>
            static class Names
            {
                public static bool Same(string a, string b) => string.Equals(Bare(a), Bare(b), StringComparison.OrdinalIgnoreCase);

                static string Bare(string name) => name.Replace("_", "");

                public static string Pascal(string name)
                {
                    var words = name.Split(new[] { '_' }, StringSplitOptions.RemoveEmptyEntries);
                    return string.Concat(Array.ConvertAll(words, w => char.ToUpperInvariant(w[0]) + w.Substring(1)));
                }

                /// <summary>A type as it's written in C#: <c>int</c>, not <c>Int32</c>.</summary>
                public static string Of(Type type)
                {
                    if (type.IsEnum)
                    {
                        return type.Name;
                    }
                    switch (Type.GetTypeCode(type))
                    {
                        case TypeCode.Int32:
                            return "int";
                        case TypeCode.Int64:
                            return "long";
                        case TypeCode.Single:
                            return "float";
                        case TypeCode.Boolean:
                            return "bool";
                        case TypeCode.String:
                        case TypeCode.Double:
                        case TypeCode.Decimal:
                        case TypeCode.Byte:
                            return type.Name.ToLowerInvariant();
                        default:
                            return type.Name;
                    }
                }

                /// <summary>The one of <paramref name="known"/> that a slip of the keyboard would make <paramref name="name"/>.</summary>
                public static string Closest(string name, List<string> known)
                {
                    string bare = Bare(name).ToLowerInvariant();
                    string closest = null;
                    int least = Math.Max(1, bare.Length / 3) + 1;
                    foreach (string k in known)
                    {
                        // The compiler's own have a < in them.
                        int off = k.Contains("<") ? least : Apart(bare, Bare(k).ToLowerInvariant());
                        if (off < least)
                        {
                            (closest, least) = (k, off);
                        }
                    }
                    return closest;
                }

                /// <summary>How many letters to add, take away, change or swap with the next make one the other.</summary>
                static int Apart(string a, string b)
                {
                    var d = new int[a.Length + 1, b.Length + 1];
                    for (int i = 0; i <= a.Length; i++)
                    {
                        for (int j = 0; j <= b.Length; j++)
                        {
                            if (i == 0 || j == 0)
                            {
                                d[i, j] = i + j;
                                continue;
                            }
                            int change = d[i - 1, j - 1] + (a[i - 1] == b[j - 1] ? 0 : 1);
                            d[i, j] = Math.Min(change, Math.Min(d[i - 1, j], d[i, j - 1]) + 1);
                            if (i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1])
                            {
                                d[i, j] = Math.Min(d[i, j], d[i - 2, j - 2] + 1);
                            }
                        }
                    }
                    return d[a.Length, b.Length];
                }
            }
        }
    }
}
