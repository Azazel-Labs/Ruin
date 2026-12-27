#nullable enable

using System;
using System.Collections;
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
    private readonly Dictionary<string, MethodInfo> _methods = new();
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
            case "call":
                var call = argument.AsGodotArray();
                return Call(call[0].AsString(), call[1].AsGodotArray());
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
            string at = use["field"].AsString();
            if (at.Length > 0)
            {
                shown.AddField(at, place);
            }
            if (what == "edited" && !shown.Member.CanSet)
            {
                Say(place, name, $"{Class}.{shown.Member.Name} can't be set, so what's typed there is lost. Give it a setter");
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
                    _methods[name] = method;
                    _view.Call(GiveCall, name, handler);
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

    private Variant Call(string name, Godot.Collections.Array given)
    {
        if (!_methods.TryGetValue(name, out var method))
        {
            return default;
        }
        var takes = method.GetParameters();
        var arguments = new object?[takes.Length];
        for (int i = 0; i < takes.Length; i++)
        {
            if (i >= given.Count)
            {
                arguments[i] = takes[i].DefaultValue;
            }
            else if (!Read(given[i], takes[i].ParameterType, out arguments[i]))
            {
                Say("", name + "()", $"was given {given[i]}, and {Written(method)} takes a {Names.Of(takes[i].ParameterType)}");
                return default;
            }
        }
        return Values.ToVariant(Values.Plain(method.Invoke(_page, BindingFlags.DoNotWrapExceptions, null, arguments, null)));
    }

    /// <summary>A value of the page's as a <paramref name="type"/>. A record is the game's own object that it shows.</summary>
    private bool Read(Variant value, Type type, out object? read)
    {
        if (value.VariantType == Variant.Type.Dictionary && value.AsGodotDictionary().TryGetValue(Tag, out var tag))
        {
            string[] at = tag.AsString().Split(':');
            read = _shown.TryGetValue(at[0], out var shown) ? shown.Object(at.Length > 1 ? int.Parse(at[1]) : -1) : null;
            return read is null || type.IsInstanceOfType(read);
        }
        return Values.Read(value, type, out read);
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

        /// <summary>The object of a record, or of row <paramref name="i"/>.</summary>
        public object? Object(int i) => _records.ElementAtOrDefault(Math.Max(i, 0));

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
            if (now is IEnumerable list and not string and not IDictionary and not Godot.Collections.Dictionary)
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
            if (record?.GetType() is Type type && type != _type)
            {
                FindFields(type, record);
            }
            for (int f = 0; f < _fields.Count; f++)
            {
                object? now = record switch
                {
                    null => null,
                    Godot.Collections.Dictionary d => d.TryGetValue(_fields[f].Name, out var v) ? v.Obj : null,
                    IDictionary d => d[_fields[f].Name],
                    _ => _members[f]?.Get(record),
                };
                Keep(ref cell, Values.Plain(now));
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
                _members[f] = Member.Find(type, typeof(object), name, publicOnly: true);
                if (_members[f] is not null)
                {
                    continue;
                }
                string wrong;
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
                _of.Say(place, "." + name, wrong);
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

    /// <summary>A property or a field, by the name markup has for it.</summary>
    private sealed class Member
    {
        private readonly PropertyInfo? _property;
        private readonly FieldInfo? _field;

        private Member(PropertyInfo property) => _property = property;

        private Member(FieldInfo field) => _field = field;

        public string Name => _property?.Name ?? _field!.Name;

        public Type Type => _property?.PropertyType ?? _field!.FieldType;

        public bool CanSet => _property?.SetMethod is not null || _field is { IsInitOnly: false, IsLiteral: false };

        public object? Get(object of) => _property is not null
            ? _property.GetValue(of, BindingFlags.DoNotWrapExceptions, null, null, null)
            : _field!.GetValue(of);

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
