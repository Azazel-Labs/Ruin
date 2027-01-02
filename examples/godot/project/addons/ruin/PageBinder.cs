#nullable enable

using System;
using System.Collections;
using System.Collections.Concurrent;
using System.Collections.Generic;
using System.Diagnostics.CodeAnalysis;
using System.Globalization;
using System.Linq;
using System.Reflection;
using Godot;

namespace Ruin;

/// <summary>
/// Matches a page's names to the class that shows it. The page says which names it uses, and only those are looked for.
/// Each frame their values are read and compared with what the page was last given, so an ordinary property is enough:
/// nothing has to say that it changed.
/// </summary>
[UnconditionalSuppressMessage("Trimming", "IL2070", Justification = "Godot keeps the whole of a game's assembly when it trims an export")]
[UnconditionalSuppressMessage("Trimming", "IL2075", Justification = "Godot keeps the whole of a game's assembly when it trims an export")]
internal sealed class PageBinder
{
    private static readonly StringName Give = "_give";
    private static readonly StringName GiveFields = "_give_fields";
    private static readonly StringName GiveCall = "_give_call";
    private static readonly StringName Warn = "_warn";

    /// <summary>What a record says it is when the page hands it back: <c>shop:3</c>. Markup can't read such a name.</summary>
    private const string Tag = "#";

    private readonly RuinPage _page;
    private readonly Control _view;
    private readonly Dictionary<string, Shown> _shown = new();
    private readonly Dictionary<(string Name, int Given), MethodInfo> _methods = new();
    /// <summary>What was said already: the page is opened again each time it's saved.</summary>
    private readonly HashSet<string> _said = new();

    public PageBinder(RuinPage page, Control view)
    {
        _page = page;
        _view = view;
    }

    private string Class => _page.GetType().Name;

    /// <summary>What the extension asks: see <c>_follow</c> in data.rs.</summary>
    public Variant Asked(string what, Variant argument)
    {
        switch (what)
        {
            case "uses":
                Find(argument.AsGodotArray<Godot.Collections.Dictionary>());
                break;
            case "frame":
                foreach (var (name, shown) in _shown)
                {
                    if (shown.Changed(out var value) is var how and not Change.None
                        && !_view.Call(how == Change.Fields ? GiveFields : Give, name, value).AsBool())
                    {
                        _shown.Remove(name); // The game gave it by itself, with SetData.
                    }
                }
                break;
            case "typed":
                var typed = argument.AsGodotArray();
                if (_shown.TryGetValue(typed[0].AsString(), out var field))
                {
                    field.Typed(typed[1]);
                }
                break;
            case "edited":
                var edited = argument.AsGodotArray();
                var at = Origin.Of(edited, 0);
                if (_shown.TryGetValue(at.Name, out var of))
                {
                    of.Edited(at, edited[1]);
                }
                break;
            case "call":
                var call = argument.AsGodotArray();
                return Call(call[0].AsString(), call[1].AsGodotArray(), call[2].AsGodotArray());
        }
        return default;
    }

    // Finding what the page asks for.

    private void Find(Godot.Collections.Array<Godot.Collections.Dictionary> uses)
    {
        _shown.Clear();
        _methods.Clear();
        _said.Clear();
        foreach (var use in uses)
        {
            if (use["own"].AsBool())
            {
                continue;
            }
            string name = use["name"].AsString();
            string what = use["what"].AsString();
            string place = use["place"].AsString();
            if (what is "function" or "handler")
            {
                FindMethod(name, use["count"].AsInt32(), what == "handler", place);
                continue;
            }
            if (!_shown.TryGetValue(name, out var shown))
            {
                if (Member.Find(_page.GetType(), typeof(RuinPage), name) is not Member member)
                {
                    Say(place, name, Missing(name));
                    _view.Call(Give, name, default(Variant)); // Shown as nothing, and said once.
                    continue;
                }
                _shown[name] = shown = new Shown(this, name, member);
            }
            shown.Listed |= what == "list";
            string at = use["field"].AsString();
            if (what == "field" && at == "length")
            {
                shown.Length ??= place;
            }
            else if (at.Length > 0)
            {
                shown.AddField(at, place);
            }
            if (what == "edited" && !shown.Member.CanSet)
            {
                Say(place, name, $"{Class}.{shown.Member.Name} can't be set, so what's typed there is lost. Give it a setter");
            }
        }
        foreach (var shown in _shown.Values)
        {
            // `items.length` is how many a list has, which the page counts itself. Only all of its uses say what's a list.
            if (shown.Length is string place && !shown.Listed && !shown.IsList)
            {
                shown.AddField("length", place);
            }
        }
    }

    private void FindMethod(string name, int given, bool handler, string place)
    {
        const BindingFlags declared = BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.Instance
            | BindingFlags.Static | BindingFlags.DeclaredOnly;
        MethodInfo? other = null;
        for (var type = _page.GetType(); type != null && type != typeof(RuinPage); type = type.BaseType)
        {
            foreach (var method in type.GetMethods(declared).Where(m => Names.Same(m.Name, name)))
            {
                var takes = method.GetParameters();
                if (given <= takes.Length && takes.Skip(given).All(p => p.IsOptional))
                {
                    _methods[(name, given)] = method;
                    // What an instance's own method returns may go by the page's fields: canBuy(price) by its gold.
                    _view.Call(GiveCall, name, handler, !method.IsStatic);
                    return;
                }
                other = method;
            }
        }
        string values = given == 1 ? "1 value" : $"{given} values";
        string wrong = other is null ? Missing(name, given, handler) : $"it's given {values} here, and {Written(other)} takes {other.GetParameters().Length}";
        Say(place, name + "()", wrong);
    }

    private string Missing(string name, int given = -1, bool handler = false)
    {
        string wanted = Names.Pascal(name);
        const BindingFlags any = BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.Instance | BindingFlags.Static;
        const BindingFlags declared = any | BindingFlags.DeclaredOnly;
        var known = new List<string>();
        for (var type = _page.GetType(); type != null && type != typeof(RuinPage); type = type.BaseType)
        {
            known.AddRange(given >= 0
                ? type.GetMethods(declared).Where(m => !m.IsSpecialName).Select(m => m.Name)
                : type.GetProperties(declared).Select(p => p.Name).Concat(type.GetFields(declared).Select(f => f.Name)));
        }
        if (Names.Closest(name, known) is string close)
        {
            return $"{Class} has no {(given < 0 ? "" : "method ")}{wanted}. Did you mean {close}?";
        }
        if (given < 0 && typeof(RuinPage).GetProperties(any).Any(p => Names.Same(p.Name, name)))
        {
            return $"{wanted} is what every Godot control has, not one of {Class}'s own. Call the page's something else";
        }
        string add = given < 0
            ? $"public int {wanted} {{ get; set; }}"
            : $"{(handler ? "void" : "string")} {wanted}({string.Join(", ", Enumerable.Range(0, given).Select(i => $"int {(char)('a' + i)}"))}) {{ }}";
        return $"{Class} has no {(given < 0 ? "" : "method ")}{wanted}. It would be: {add}";
    }

    private string Written(MethodInfo method) =>
        $"{Class}.{method.Name}({string.Join(", ", method.GetParameters().Select(p => $"{Names.Of(p.ParameterType)} {p.Name}"))})";

    internal void Say(string place, string name, string wrong)
    {
        string text = $"{(place.Length > 0 ? place + ": " : "")}`{name}`: {wrong}";
        if (_said.Add(text))
        {
            _view.Call(Warn, text);
        }
    }

    // Calling its methods.

    /// <summary>Which of the page's values an argument is from: see <c>origin</c> in data.rs.</summary>
    private readonly record struct Origin(string Part, string Name, int Row, string Field, string[] Key)
    {
        public static Origin Of(Godot.Collections.Array all, int i)
        {
            if (i >= all.Count || all[i].VariantType == Variant.Type.Nil)
            {
                return new Origin("", "", -1, "", Array.Empty<string>());
            }
            var from = all[i].AsGodotArray();
            return new Origin(from[0].AsString(), from[1].AsString(), from[2].AsInt32(), from[3].AsString(), from[4].AsStringArray());
        }
    }

    private Variant Call(string name, Godot.Collections.Array given, Godot.Collections.Array origins)
    {
        if (!_methods.TryGetValue((name, given.Count), out var method))
        {
            return default;
        }
        var takes = method.GetParameters();
        var arguments = new object?[takes.Length];
        for (int i = 0; i < takes.Length; i++)
        {
            var from = Origin.Of(origins, i);
            if (i >= given.Count)
            {
                arguments[i] = takes[i].DefaultValue;
                continue;
            }
            object? own = null;
            // The class may have changed its list since the page was drawn, and what was pressed may be gone. A plain value is
            // itself, wherever it came from.
            if (from.Part is "row" or "item" or "field" && _shown.TryGetValue(from.Name, out var list)
                && (from.Part == "row" || IsRecord(given[i], out _)
                    || from.Part == "field" && list.Object(from.Row, from.Field) is object field && !Values.IsPlain(field.GetType())))
            {
                int now = list.RowNow(from.Row, from.Key, out own);
                if (now < 0)
                {
                    return default;
                }
                if (from.Part == "row")
                {
                    given[i] = now;
                }
            }
            if (!Read(given[i], from, own, takes[i].ParameterType, out arguments[i]))
            {
                bool whole = arguments[i] is not null && Values.IsNumber(takes[i].ParameterType);
                object what = arguments[i]?.GetType().Name ?? (object)given[i];
                Say("", name + "()", $"was given {what}, and {Written(method)} takes a {Names.Of(takes[i].ParameterType)}"
                    + (whole ? ". For its row, name it, {{for item, row in items}}, and give it row" : ""));
                return default;
            }
        }
        return Values.ToVariant(Values.Plain(method.Invoke(_page, BindingFlags.DoNotWrapExceptions, null, arguments, null)));
    }

    /// <summary>
    /// A value of the page's as a <paramref name="type"/>. A record is the game's own object that it shows, and
    /// <paramref name="now"/> the item it's from, if that was looked for.
    /// </summary>
    private bool Read(Variant value, Origin from, object? now, Type type, out object? read)
    {
        if (IsRecord(value, out string tag))
        {
            string[] at = tag.Split(':');
            read = now ?? (_shown.TryGetValue(at[0], out var shown) ? shown.Object(at.Length > 1 ? int.Parse(at[1]) : -1) : null);
            return read is null ? !type.IsValueType : type.IsInstanceOfType(read);
        }
        if (from.Part is "field" or "value" && _shown.TryGetValue(from.Name, out var of)
            && (now is null ? of.Object(from.Row, from.Field) : Shown.At(now, from.Field)) is object own && !Values.IsPlain(own.GetType()))
        {
            read = own;
            return type.IsInstanceOfType(own);
        }
        return Values.Read(value, type, out read);
    }

    private static bool IsRecord(Variant value, out string tag)
    {
        tag = value.VariantType == Variant.Type.Dictionary && value.AsGodotDictionary().TryGetValue(Tag, out var v) ? v.AsString() : "";
        return tag.Length > 0;
    }

    /// <summary>What the page is to be given: nothing, all of a value, or some fields of a list's rows.</summary>
    private enum Change { None, All, Fields }

    /// <summary>A value the page shows: a plain one, a record's fields, or a list's.</summary>
    private sealed class Shown
    {
        private readonly PageBinder _of;
        private readonly string _name;
        public readonly Member Member;
        private readonly List<(string Name, string Place)> _fields = new();

        /// <summary>What the page was last given: a plain value, or each record's fields after another.</summary>
        private object? _plain;
        private readonly List<object?> _cells = new();
        private readonly List<object?> _records = new();
        /// <summary>Which cells changed in the frame being read.</summary>
        private readonly List<int> _changed = new();
        private Kind _kind = Kind.Nothing;

        /// <summary>The fields of the last type of record, and that type: a list's are nearly always of one.</summary>
        private Type? _type;
        private Member?[] _members = Array.Empty<Member?>();

        private enum Kind { Nothing, Plain, Record, List }

        public Shown(PageBinder of, string name, Member member) => (_of, _name, Member) = (of, name, member);

        public void AddField(string name, string place)
        {
            if (!_fields.Any(f => f.Name == name))
            {
                _fields.Add((name, place));
            }
        }

        /// <summary>Whether the page goes through it with <c>{{for …}}</c>, as it can a dictionary's entries.</summary>
        public bool Listed;

        /// <summary>Where the page first asks for its <c>length</c>.</summary>
        public string? Length;

        /// <summary>Whether its type says that it's a list, and no dictionary.</summary>
        public bool IsList => Member.Type != typeof(string) && typeof(IEnumerable).IsAssignableFrom(Member.Type)
            && !typeof(IDictionary).IsAssignableFrom(Member.Type) && !typeof(Godot.Collections.Dictionary).IsAssignableFrom(Member.Type);

        /// <summary>The object of a record, or of row <paramref name="i"/>.</summary>
        public object? Object(int i) => _records.ElementAtOrDefault(Math.Max(i, 0));

        /// <summary>The class's own at a field of a row, or for a value that's no list, of that.</summary>
        public object? Object(int i, string field) => At(_kind == Kind.Plain ? Member.Get(_of._page) : Object(i), field);

        public static object? At(object? own, string field)
        {
            return own is null || field.Length == 0 ? own : ReadField(own, field, Member.Find(own.GetType(), field));
        }

        /// <summary>
        /// Where what was drawn as row <paramref name="row"/> is in the list now, or -1, and what's there. The fields in
        /// <paramref name="key"/> alone say which it is. Without any, it's the object itself, or in a list that's made anew each
        /// time, one that shows the same.
        /// </summary>
        public int RowNow(int row, string[] key, out object? record)
        {
            int at = Find(row, key, out var now);
            record = at < 0 ? null : now[at];
            return at;
        }

        private int Find(int row, string[] key, out List<object?> found)
        {
            var now = found = new List<object?>();
            if (Member.Get(_of._page) is not IEnumerable list || row < 0 || row >= _records.Count)
            {
                return -1;
            }
            now.AddRange(list.Cast<object?>());
            object? was = _records[row];
            bool objects = was is not null and not string && !was.GetType().IsValueType;
            // One that's worked out from a whole object says no more than that it's the same one.
            int[] by = Array.ConvertAll(key, name => name.Length > 0 ? _fields.FindIndex(f => f.Name == name)
                : objects || _fields.Count > 0 ? -1 : 0);
            bool whole = by.Contains(-1);
            if (by.Length > 0 && !whole)
            {
                return Nearest(now.Count, row, i => by.All(f => Same(now[i], row, f)));
            }
            if (objects)
            {
                int same = Nearest(now.Count, row, i => ReferenceEquals(now[i], was));
                // When the list has others that were drawn, one that looks like it is another.
                if (same >= 0 || now.Any(n => n is not null && _records.Any(r => ReferenceEquals(r, n))))
                {
                    return same;
                }
            }
            if (Nearest(now.Count, row, i => Alike(now[i], row) == Width) is >= 0 and int alike)
            {
                return alike;
            }
            // It changed where it is, unless what's there now is another.
            if (whole || row >= now.Count
                || Enumerable.Range(0, _records.Count).Any(i => Alike(now[row], i) == Width))
            {
                return -1;
            }
            // A cheaper lamp is still that lamp, and a bell isn't.
            return Width == 1 && !objects || Alike(now[row], row) * 2 >= Width ? row : -1;
        }

        private int Width => Math.Max(_fields.Count, 1);

        /// <summary>How many of what the page shows of row <paramref name="row"/> is so of <paramref name="record"/> too.</summary>
        private int Alike(object? record, int row) => Enumerable.Range(0, Width).Count(f => Same(record, row, f));

        private bool Same(object? record, int row, int f)
            => Equals(Values.Plain(_fields.Count == 0 ? record : ReadField(record, f)), _cells[row * Width + f]);

        private static int Nearest(int count, int row, Func<int, bool> isIt)
        {
            for (int by = 0; by <= Math.Max(row, count); by++)
            {
                foreach (int at in new[] { row - by, row + by })
                {
                    if (at >= 0 && at < count && isIt(at))
                    {
                        return at;
                    }
                }
            }
            return -1;
        }

        /// <summary>Field <paramref name="f"/> of a record.</summary>
        private object? ReadField(object? record, int f)
        {
            if (record?.GetType() is Type type && type != _type)
            {
                FindFields(type, record);
            }
            return record is null ? null : ReadField(record, _fields[f].Name, _members[f]);
        }

        private static object? ReadField(object record, string name, Member? member) => record switch
        {
            Godot.Collections.Dictionary d => d.TryGetValue(name, out var v) ? v.Obj : name == "length" ? d.Count : null,
            IDictionary d => Slots.Has(d, name) ? d[name] : name == "length" ? d.Count : null,
            _ => member?.Get(record),
        };

        /// <summary>Whether a field of a dictionary is how many it has: <c>length</c>, unless it has such a key.</summary>
        private static bool Counts(object record, string name) => name == "length" && record switch
        {
            Godot.Collections.Dictionary d => !d.ContainsKey(name),
            IDictionary d => !Slots.Has(d, name),
            _ => false,
        };

        /// <summary>Reads it, and says whether the page is to be given another value.</summary>
        public Change Changed(out Variant value)
        {
            value = default;
            object? now;
            try
            {
                now = Member.Get(_of._page);
            }
            catch (Exception e)
            {
                _of.Say("", _name, $"reading {_of.Class}.{Member.Name} failed: {e.Message}");
                now = null;
            }
            if (now is Variant v)
            {
                now = v.Obj;
            }
            if (now is IEnumerable list and not string && (Listed || now is not IDictionary and not Godot.Collections.Dictionary))
            {
                bool all = ReadList(list) || _kind != Kind.List || _changed.Count > _records.Count / 2 + 1;
                _kind = Kind.List;
                value = all ? RowsToVariant() : _changed.Count > 0 ? FieldsToVariant() : default;
                return all ? Change.All : _changed.Count > 0 ? Change.Fields : Change.None;
            }
            if (_fields.Count > 0)
            {
                _changed.Clear();
                int cell = 0;
                bool changed = ReadRecord(0, now, ref cell) || _kind != Kind.Record || _changed.Count > 0;
                _kind = Kind.Record;
                value = changed && now is not null ? RecordToVariant(0, _name) : default;
                return changed ? Change.All : Change.None;
            }
            object? plain = Values.Plain(now);
            if (_kind == Kind.Plain && Equals(plain, _plain))
            {
                return Change.None;
            }
            (_kind, _plain) = (Kind.Plain, plain);
            value = Values.ToVariant(plain);
            return Change.All;
        }

        /// <summary>Takes what the user typed or picked. What the class makes of it is on the page in the next frame.</summary>
        public void Typed(Variant value)
        {
            if (!Member.CanSet || !Values.Read(value, Member.Type, out object? read))
            {
                _kind = Kind.Nothing; // Shown again as it is.
                return;
            }
            _plain = Values.Plain(read);
            Member.Set(_of._page, read);
        }

        /// <summary>
        /// Takes what the user typed or picked in a row, in a field of one or in a record's: it's set in the class's own
        /// object. A row that's gone by now takes nothing.
        /// </summary>
        public void Edited(Origin from, Variant value)
        {
            object? own = Member.Get(_of._page);
            own = own is Variant held ? held.Obj : own;
            object? record = own;
            int row = from.Part == "value" ? -1 : RowNow(from.Row, from.Key, out record);
            if (own is null || row < 0 && from.Part != "value")
            {
                return;
            }
            string? wrong = null;
            object? read = null;
            bool took;
            if (row < 0)
            {
                took = Put(own, from.Field, Member.CanSet, value, out read, ref wrong);
                if (took && own.GetType().IsValueType)
                {
                    Member.Set(_of._page, own);
                }
            }
            else if (EntryKey(own, record) is object key)
            {
                took = PutEntry(own, key, from.Field, value, out read, ref wrong);
            }
            else
            {
                // What's worked out each time is a list of its own, and a struct in it a copy.
                bool keeps = Slots.Keeps(own) && (Member.CanSet || ReferenceEquals(Member.Get(_of._page), own));
                if (from.Field.Length > 0)
                {
                    took = record is not null && Put(record, from.Field, keeps, value, out read, ref wrong);
                }
                else if (keeps)
                {
                    took = Values.Read(value, Slots.Holds(own, record), out read);
                    record = read;
                }
                else
                {
                    took = false;
                    wrong = "an item of it can't be set, so what's typed there is lost";
                }
                if (took && keeps && (from.Field.Length == 0 || record!.GetType().IsValueType))
                {
                    Slots.Set(own, row, record);
                }
            }
            if (wrong is not null)
            {
                string place = _fields.Find(f => f.Name == from.Field).Place ?? "";
                _of.Say(place, from.Field.Length == 0 ? _name : $"{_name}.{from.Field}", wrong);
            }
            if (!took)
            {
                _kind = Kind.Nothing; // Shown again as it is.
                return;
            }
            int f = _fields.Count == 0 ? 0 : _fields.FindIndex(f => f.Name == from.Field);
            int cell = Math.Max(from.Row, 0) * Width + f;
            if (f >= 0 && cell < _cells.Count)
            {
                _cells[cell] = Values.Plain(read); // What the class makes of it is on the page in the next frame.
            }
            if (row >= 0 && record?.GetType().IsValueType == true)
            {
                _records[from.Row] = record;
            }
        }

        /// <summary>
        /// Sets what's at <paramref name="path"/> in a record. <paramref name="keeps"/> is whether what has the record keeps
        /// another in its place, which a struct needs. False for what's no value of its type, and where it can't be set, which
        /// <paramref name="wrong"/> then says.
        /// </summary>
        private static bool Put(object record, string path, bool keeps, Variant value, out object? read, ref string? wrong)
        {
            read = null;
            if (record is Godot.Collections.Dictionary or IDictionary)
            {
                if (Counts(record, path))
                {
                    wrong = "how many a dictionary has can't be set, so what's typed there is lost";
                    return false;
                }
                if (!Slots.Keeps(record))
                {
                    wrong = "the dictionary is read-only, so what's typed there is lost";
                    return false;
                }
                if (record is IDictionary own && !Slots.KeyedByText(own))
                {
                    wrong = "the dictionary's keys aren't text, so what's typed there is lost";
                    return false;
                }
                object? was = ReadField(record, path, null);
                return Values.Read(value, Slots.Holds(record, was), out read) && Slots.Set(record, path, read);
            }
            if (Member.Find(record.GetType(), path) is not Member member)
            {
                return false;
            }
            if (member.Stuck(keeps) is Member stuck)
            {
                wrong = stuck.CanSet
                    ? $"{stuck.Owner.Name} is a struct, and this is a copy of it, so what's typed there is lost. Make it a class"
                    : $"{stuck.Owner.Name}.{stuck.Name} can't be set, so what's typed there is lost. Give it a setter";
                return false;
            }
            return Values.Read(value, member.Type, out read) && member.Put(record, read);
        }

        /// <summary>The key of a dictionary's entry, or null when it's a row of a list.</summary>
        private static object? EntryKey(object own, object? entry)
        {
            bool isEntry = entry?.GetType() is { IsGenericType: true } type
                && type.GetGenericTypeDefinition() == typeof(KeyValuePair<,>) && own is not IList && Slots.Keyed(own);
            return isEntry ? Member.Find(entry!.GetType(), "key")!.Get(entry) : null;
        }

        /// <summary>Sets what a dictionary has for a key, or a field of it: the entries it gives out are copies.</summary>
        private static bool PutEntry(object entries, object key, string path, Variant value, out object? read, ref string? wrong)
        {
            read = null;
            int dot = path.IndexOf('.');
            if (!Names.Same(dot < 0 ? path : path[..dot], "value"))
            {
                wrong = "a dictionary's key can't be set, so what's typed there is lost";
                return false;
            }
            object? held = Slots.Get(entries, key);
            if (dot < 0)
            {
                if (!Slots.Keeps(entries))
                {
                    wrong = "the dictionary is read-only, so what's typed there is lost";
                    return false;
                }
                return Values.Read(value, Slots.Holds(entries, held), out read) && Slots.Set(entries, key, read);
            }
            held = held is Variant v ? v.Obj : held;
            if (held is null || !Put(held, path[(dot + 1)..], Slots.Keeps(entries), value, out read, ref wrong))
            {
                return false;
            }
            return !held.GetType().IsValueType || Slots.Set(entries, key, held);
        }

        /// <summary>Reads the rows, and says whether there are more or fewer. What else changed is in <c>_changed</c>.</summary>
        private bool ReadList(IEnumerable list)
        {
            _changed.Clear();
            bool changed = false;
            int count = 0, cell = 0;
            if (list is IList rows)
            {
                for (; count < rows.Count; count++)
                {
                    changed |= ReadRecord(count, rows[count], ref cell);
                }
            }
            else
            {
                foreach (object? row in list)
                {
                    changed |= ReadRecord(count++, row, ref cell);
                }
            }
            if (count < _records.Count)
            {
                _records.RemoveRange(count, _records.Count - count);
                _cells.RemoveRange(cell, _cells.Count - cell);
                changed = true;
            }
            return changed;
        }

        /// <summary>Reads a record's fields, from <paramref name="cell"/> on, and says whether it's one more.</summary>
        private bool ReadRecord(int i, object? record, ref int cell)
        {
            bool more = i >= _records.Count;
            if (more)
            {
                _records.Add(record);
            }
            else
            {
                _records[i] = record;
            }
            if (_fields.Count == 0)
            {
                Keep(ref cell, Values.Plain(record));
                return more;
            }
            for (int f = 0; f < _fields.Count; f++)
            {
                Keep(ref cell, Values.Plain(ReadField(record, f)));
            }
            return more;
        }

        private void Keep(ref int cell, object? now)
        {
            int at = cell++;
            if (at == _cells.Count)
            {
                _cells.Add(now);
            }
            else if (!Equals(_cells[at], now))
            {
                _cells[at] = now;
                _changed.Add(at);
            }
        }

        private void FindFields(Type type, object record)
        {
            _type = type;
            _members = new Member?[_fields.Count];
            if (record is IDictionary or Godot.Collections.Dictionary)
            {
                return;
            }
            for (int f = 0; f < _fields.Count; f++)
            {
                var (name, place) = _fields[f];
                _members[f] = Member.Find(type, name);
                if (_members[f] is not null)
                {
                    continue;
                }
                string wrong;
                string whole = name;
                // Of `value.price`, the first that isn't there.
                for (int dot; (dot = name.IndexOf('.')) >= 0; name = name[(dot + 1)..])
                {
                    if (Member.Find(type, name[..dot]) is not Member outer)
                    {
                        name = name[..dot];
                        break;
                    }
                    type = outer.Type;
                }
                if (type.FullName!.StartsWith("System.ValueTuple`"))
                {
                    wrong = "C# forgets the names in a tuple. Make it a record: record Item(string Name, int Price)";
                }
                else if (Names.Closest(name, type.GetProperties().Select(p => p.Name).Concat(type.GetFields().Select(p => p.Name))) is string close)
                {
                    wrong = $"{type.Name} has no {Names.Pascal(name)}. Did you mean {close}?";
                }
                else
                {
                    wrong = $"{type.Name} has no public {Names.Pascal(name)}";
                }
                _of.Say(place, "." + whole, wrong);
                type = record.GetType();
            }
        }

        private Variant RecordToVariant(int i, string tag)
        {
            if (_fields.Count == 0)
            {
                object? record = _records[i];
                return record is null || Values.IsPlain(record.GetType())
                    ? Values.ToVariant(_cells[i])
                    : new Godot.Collections.Dictionary { [Tag] = tag };
            }
            var fields = new Godot.Collections.Dictionary { [Tag] = tag };
            for (int f = 0; f < _fields.Count; f++)
            {
                fields[_fields[f].Name] = Values.ToVariant(_cells[i * _fields.Count + f]);
            }
            return fields;
        }

        /// <summary>A row, a field and its value, for each that changed: see <c>_give_fields</c>.</summary>
        private Variant FieldsToVariant()
        {
            var fields = new Godot.Collections.Array();
            int width = Math.Max(_fields.Count, 1);
            foreach (int cell in _changed)
            {
                fields.Add(cell / width);
                fields.Add(_fields.Count == 0 ? "" : _fields[cell % width].Name);
                fields.Add(Values.ToVariant(_cells[cell]));
            }
            return fields;
        }

        private Variant RowsToVariant()
        {
            var rows = new Godot.Collections.Array();
            for (int i = 0; i < _records.Count; i++)
            {
                rows.Add(RecordToVariant(i, $"{_name}:{i}"));
            }
            return rows;
        }
    }

    /// <summary>
    /// What a list has in a row and a dictionary for a key, of C#'s own and of Godot's, whose generic ones are neither an
    /// <c>IList</c> nor an <c>IDictionary</c>.
    /// </summary>
    private static class Slots
    {
        private static PropertyInfo? Indexer(Type type) => type.GetProperties(BindingFlags.Public | BindingFlags.Instance)
            .FirstOrDefault(p => p.GetIndexParameters().Length == 1);

        private static bool IsReadOnly(object of) => of switch
        {
            IList list => list.IsReadOnly,
            IDictionary entries => entries.IsReadOnly,
            _ => of.GetType().GetProperty("IsReadOnly")?.GetValue(of) is true,
        };

        /// <summary>Whether another value can be put in it.</summary>
        public static bool Keeps(object of) => (of is IList or IDictionary || Indexer(of.GetType())?.SetMethod is not null) && !IsReadOnly(of);

        /// <summary>Whether it goes by keys, and not by the number of a row.</summary>
        public static bool Keyed(object of) => of is IDictionary or Godot.Collections.Dictionary
            || of.GetType().GetInterfaces().Any(i => i.IsGenericType && i.GetGenericTypeDefinition() == typeof(IDictionary<,>));

        /// <summary>
        /// Whether a dictionary has an entry of that name. One whose keys are numbers, say, isn't asked: an ImmutableDictionary throws.
        /// </summary>
        public static bool Has(IDictionary of, string name) => KeyedByText(of) && of.Contains(name);

        public static bool KeyedByText(IDictionary of) => Texts.GetOrAdd(of.GetType(), type =>
        {
            var keys = type.GetInterfaces().Where(i => i.IsGenericType && i.GetGenericTypeDefinition() == typeof(IDictionary<,>))
                .Select(i => i.GetGenericArguments()[0]).ToList();
            return keys.Count == 0 || keys.Any(key => key.IsAssignableFrom(typeof(string)));
        });

        private static readonly ConcurrentDictionary<Type, bool> Texts = new();

        /// <summary>The type of what it holds, where <paramref name="now"/> is.</summary>
        public static Type Holds(object of, object? now)
        {
            var type = of.GetType().GetElementType() ?? Indexer(of.GetType())?.PropertyType;
            if (type is not null && type != typeof(object) && type != typeof(Variant))
            {
                return type;
            }
            // An int stays one, as far as what's typed is one.
            now = now is Variant v ? v.Obj : now;
            return now is null || !Values.IsPlain(now.GetType()) ? typeof(Variant) : now.GetType();
        }

        public static object? Get(object of, object key) => of is IDictionary entries
            ? entries[key]
            : Indexer(of.GetType())?.GetValue(of, BindingFlags.DoNotWrapExceptions, null, new[] { key }, null);

        public static bool Set(object of, object key, object? value)
        {
            if (of is IList list)
            {
                list[(int)key] = value;
                return true;
            }
            if (of is IDictionary entries)
            {
                entries[key] = value;
                return true;
            }
            if (Indexer(of.GetType()) is not PropertyInfo indexer)
            {
                return false;
            }
            // Godot's own hold a Variant, and have one for a key.
            if (indexer.GetIndexParameters()[0].ParameterType == typeof(Variant) && key is string name)
            {
                key = (Variant)name;
            }
            if (indexer.PropertyType == typeof(Variant) && value is not Variant)
            {
                value = Values.ToVariant(value);
            }
            indexer.SetValue(of, value, BindingFlags.DoNotWrapExceptions, null, new[] { key }, null);
            return true;
        }
    }

    /// <summary>A property or a field, by the name markup has for it.</summary>
    private sealed class Member
    {
        private readonly PropertyInfo? _property;
        private readonly FieldInfo? _field;
        /// <summary>For a field of a field, <c>value.price</c>, the first.</summary>
        private Member? _outer;

        private Member(PropertyInfo property) => _property = property;

        private Member(FieldInfo field) => _field = field;

        public string Name => _property?.Name ?? _field!.Name;

        public Type Type => _property?.PropertyType ?? _field!.FieldType;

        public bool CanSet => _property?.SetMethod is not null || _field is { IsInitOnly: false, IsLiteral: false };

        public object? Get(object of)
        {
            if (_outer is not null)
            {
                if (_outer.Get(of) is not object inner)
                {
                    return null;
                }
                of = inner;
            }
            return _property is not null
                ? _property.GetValue(of, BindingFlags.DoNotWrapExceptions, null, null, null)
                : _field!.GetValue(of);
        }

        public void Set(object of, object? value)
        {
            if (_property is not null)
            {
                _property.SetValue(of, value, BindingFlags.DoNotWrapExceptions, null, null, null);
            }
            else
            {
                _field!.SetValue(of, value);
            }
        }

        /// <summary>What it's a member of.</summary>
        public Type Owner => (_property ?? (MemberInfo)_field!).DeclaringType!;

        /// <summary>
        /// The first member on the way to this one that what's set in it is lost at, or null. <paramref name="keeps"/> is
        /// whether what has the record keeps a changed copy of it, if it's a struct.
        /// </summary>
        public Member? Stuck(bool keeps)
        {
            if (!CanSet)
            {
                return this;
            }
            return !Owner.IsValueType ? null : _outer is not null ? _outer.Stuck(keeps) : keeps ? null : this;
        }

        /// <summary>Sets it in a record, through the one that it's a field of. False when there's none.</summary>
        public bool Put(object record, object? value)
        {
            if ((_outer is null ? record : _outer.Get(record)) is not object of)
            {
                return false;
            }
            Set(of, value);
            return _outer is null || !of.GetType().IsValueType || _outer.Put(record, of);
        }

        /// <summary>A public one of a record's, or of one of those: <c>price</c>, or <c>value.price</c>.</summary>
        public static Member? Find(Type type, string path)
        {
            Member? outer = null;
            foreach (string name in path.Split('.'))
            {
                if (Find(outer?.Type ?? type, typeof(object), name, publicOnly: true) is not Member member)
                {
                    return null;
                }
                member._outer = outer;
                outer = member;
            }
            return outer;
        }

        /// <summary>
        /// The property called <paramref name="name"/>, or else the field, of <paramref name="type"/> or what it inherits
        /// under <paramref name="end"/>.
        /// </summary>
        public static Member? Find(Type type, Type end, string name, bool publicOnly = false)
        {
            var flags = BindingFlags.Public | BindingFlags.Instance | BindingFlags.Static | BindingFlags.DeclaredOnly
                | (publicOnly ? 0 : BindingFlags.NonPublic);
            for (var t = type; t != null && t != end; t = t.BaseType)
            {
                foreach (var p in t.GetProperties(flags))
                {
                    if (p.GetMethod is not null && p.GetIndexParameters().Length == 0 && Names.Same(p.Name, name))
                    {
                        return new Member(p);
                    }
                }
            }
            for (var t = type; t != null && t != end; t = t.BaseType)
            {
                foreach (var f in t.GetFields(flags))
                {
                    if (Names.Same(f.Name, name))
                    {
                        return new Member(f);
                    }
                }
            }
            return null;
        }
    }

    /// <summary>Names in markup and in C#: <c>max_health</c> and <c>maxHealth</c> are both <c>MaxHealth</c>.</summary>
    private static class Names
    {
        public static bool Same(string a, string b) => Bare(a).Equals(Bare(b), StringComparison.OrdinalIgnoreCase);

        /// <summary>A type as it's written in C#: <c>int</c>, not <c>Int32</c>.</summary>
        public static string Of(Type type) => Type.GetTypeCode(type) switch
        {
            _ when type.IsEnum => type.Name,
            TypeCode.Int32 => "int",
            TypeCode.Int64 => "long",
            TypeCode.Single => "float",
            TypeCode.Boolean => "bool",
            TypeCode.String or TypeCode.Double or TypeCode.Decimal or TypeCode.Byte => type.Name.ToLowerInvariant(),
            _ => type.Name,
        };

        private static string Bare(string name) => name.Replace("_", "");

        public static string Pascal(string name) =>
            string.Concat(name.Split('_').Where(w => w.Length > 0).Select(w => char.ToUpperInvariant(w[0]) + w[1..]));

        /// <summary>The one of <paramref name="known"/> that a slip of the keyboard would make <paramref name="name"/>.</summary>
        public static string? Closest(string name, IEnumerable<string> known)
        {
            string bare = Bare(name).ToLowerInvariant();
            return known.Where(k => !k.Contains('<'))
                .Select(k => (Name: k, Off: Apart(bare, Bare(k).ToLowerInvariant())))
                .Where(k => k.Off <= Math.Max(1, bare.Length / 3))
                .OrderBy(k => k.Off)
                .Select(k => k.Name)
                .FirstOrDefault();
        }

        /// <summary>How many letters to add, take away, change or swap with the next make one the other.</summary>
        private static int Apart(string a, string b)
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

    /// <summary>What's a value to markup, and markup's values in C#.</summary>
    private static class Values
    {
        public static bool IsPlain(Type type) =>
            type.IsPrimitive || type.IsEnum || type == typeof(string) || type == typeof(decimal);

        public static bool IsNumber(Type type) =>
            type.IsPrimitive && type != typeof(bool) && type != typeof(char) || type == typeof(decimal);

        /// <summary>A value as it's compared and shown: anything that isn't text, a number or a bool is what it says it is.</summary>
        public static object? Plain(object? value) => value switch
        {
            null or string => value,
            Variant v => Plain(v.Obj),
            _ => IsPlain(value.GetType()) ? value : value.ToString(),
        };

        public static Variant ToVariant(object? plain) => plain switch
        {
            null => default,
            string s => s,
            bool b => b,
            int i => i,
            long l => l,
            // As it's written, 0.1, and not as the double nearest to the float, 0.10000000149011612.
            float f => double.Parse(f.ToString(CultureInfo.InvariantCulture), CultureInfo.InvariantCulture),
            double d => d,
            char or Enum => plain.ToString()!,
            IConvertible n => n.ToDouble(CultureInfo.InvariantCulture),
            _ => plain.ToString()!,
        };

        public static bool Read(Variant value, Type type, out object? read)
        {
            read = null;
            if (Nullable.GetUnderlyingType(type) is Type inner)
            {
                return value.VariantType == Variant.Type.Nil || value.VariantType == Variant.Type.String && value.AsString() == ""
                    || Read(value, inner, out read);
            }
            if (type == typeof(Variant))
            {
                read = value;
                return true;
            }
            if (type == typeof(string))
            {
                read = value.ToString();
                return true;
            }
            if (type == typeof(bool))
            {
                read = value.AsBool();
                return true;
            }
            if (type.IsEnum)
            {
                return Enum.TryParse(type, value.ToString(), true, out read) && Enum.IsDefined(type, read!);
            }
            if (type == typeof(char))
            {
                string text = value.ToString();
                read = text.Length == 1 ? text[0] : null;
                return read is not null;
            }
            if (!IsPlain(type))
            {
                read = value.Obj;
                return read is null ? !type.IsValueType : type.IsInstanceOfType(read);
            }
            double number = value.VariantType == Variant.Type.String ? double.NaN : value.AsDouble();
            if (value.VariantType == Variant.Type.String
                && !double.TryParse(value.AsString(), NumberStyles.Float, CultureInfo.InvariantCulture, out number))
            {
                return false;
            }
            try
            {
                read = Convert.ChangeType(number, type, CultureInfo.InvariantCulture);
            }
            catch (Exception e) when (e is OverflowException or InvalidCastException)
            {
                return false;
            }
            return type == typeof(float) || type == typeof(double) || type == typeof(decimal)
                || Convert.ToDouble(read, CultureInfo.InvariantCulture) == number;
        }
    }
}
