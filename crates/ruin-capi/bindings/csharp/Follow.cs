// Follow.cs: a page's model that follows a view model, as C# apps have them: a class that says when a property changes
// (INotifyPropertyChanged). An extra beside Model.cs, which works without it. C# 9 and .NET Standard 2.1, so it compiles in Unity too.

using System;
using System.Collections;
using System.Collections.Generic;
using System.Collections.Specialized;
using System.ComponentModel;
using System.Globalization;
using System.Linq;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.ExceptionServices;
using System.Windows.Input;

namespace Ruin
{
    public sealed unsafe partial class Model
    {
        /// <summary>
        /// A model bound to <paramref name="page"/> that follows <paramref name="viewModel"/>. Markup reads its public
        /// properties by their names with a small first letter: <c>Gold</c> is <c>{{gold}}</c>.
        /// <list type="bullet">
        /// <item>Text, a number, a bool or an enum (as its name) is a value. What someone types into a field that shows
        /// one (<c>value="{{name}}"</c>) is set on the property, where its type has it.</item>
        /// <item>A collection is a list: <c>{{for item in shop}}</c>, and <c>{{item.price}}</c> for its items' own
        /// properties.</item>
        /// <item>Another object is a record: <c>{{hero.name}}</c>.</item>
        /// <item>A command is a handler: <c>on:activated="{{buy(i)}}"</c> executes <c>Buy</c>, unless it can't be
        /// executed. A command with a type (<c>RelayCommand&lt;int&gt;</c>) takes one argument, and any other none.</item>
        /// </list>
        /// It listens to <see cref="INotifyPropertyChanged"/>, on the items and records too, and to
        /// <see cref="INotifyCollectionChanged"/>. What doesn't say when it changes is shown as it was. A property may
        /// change on any thread; a collection, only on the page's.
        /// <para>
        /// Call <see cref="TakeEvents"/> and <see cref="Flush"/> each frame, as with any model, and <see cref="Dispose"/>
        /// to stop following. <paramref name="more"/> can name what isn't the view model's, such as functions. Throws
        /// where the page names something that neither has. It finds the properties by reflection, so a trimmed or
        /// IL2CPP build has to keep them.
        /// </para>
        /// <code>
        /// using var model = Model.Follow(page, shop, m => m.Function("money", 1, args => $"{args[0]} g"));
        /// </code>
        /// </summary>
        public static Model Follow(Document page, object viewModel, Action<Model> more = null)
        {
            if (viewModel == null)
            {
                throw new ArgumentNullException(nameof(viewModel));
            }
            var model = new Model(page);
            try
            {
                var follower = new Follower(model, viewModel);
                model.source = follower;
                more?.Invoke(model);
                follower.Start();
                model.Bind();
                return model;
            }
            catch
            {
                model.Dispose();
                throw;
            }
        }

        /// <summary>What a view model has, by its names in markup, and which of it changed.</summary>
        sealed class Follower : Source
        {
            readonly Model model;
            readonly object source;
            readonly List<Named> named = new List<Named>();
            /// <summary>Guards what the properties' own threads write: each part's <c>Changed</c>.</summary>
            readonly object changes = new object();

            public Follower(Model model, object source)
            {
                this.model = model;
                this.source = source;
            }

            public void Start()
            {
                foreach (var property in Readable(source.GetType()))
                {
                    var type = property.PropertyType;
                    if (typeof(ICommand).IsAssignableFrom(type))
                    {
                        Command(property);
                    }
                    else if (Scalar.Is(type))
                    {
                        named.Add(new Value(this, property));
                    }
                    else if (typeof(IEnumerable).IsAssignableFrom(type))
                    {
                        if (Rows.ItemsOf(type) is Type items)
                        {
                            var fields = Fields(items);
                            if (fields != null)
                            {
                                named.Add(new Rows(this, property, fields));
                            }
                        }
                    }
                    else if (Fields(type) is PropertyInfo[] fields)
                    {
                        named.Add(new Record(this, property, fields));
                    }
                }
                if (source is INotifyPropertyChanged notifies)
                {
                    notifies.PropertyChanged += Changed;
                }
                Show();
            }

            public override void Stop()
            {
                if (source is INotifyPropertyChanged notifies)
                {
                    notifies.PropertyChanged -= Changed;
                }
                foreach (var n in named)
                {
                    n.Leave();
                }
                named.Clear();
            }

            public override void Show()
            {
                foreach (var n in named)
                {
                    bool changed;
                    lock (changes)
                    {
                        changed = n.Changed;
                        n.Changed = false;
                    }
                    n.Show(changed);
                }
            }

            public override void TakeTyped()
            {
                foreach (var n in named)
                {
                    (n as Value)?.TakeTyped();
                }
            }

            public override void TakeEdit(Origin from, ModelValue typed)
            {
                foreach (var n in named)
                {
                    if (n.IsNamed(from.Name))
                    {
                        n.TakeEdit(from, typed);
                    }
                }
            }

            void Changed(object sender, PropertyChangedEventArgs e)
            {
                lock (changes)
                {
                    foreach (var n in named)
                    {
                        // No name is every one.
                        n.Changed |= string.IsNullOrEmpty(e.PropertyName) || e.PropertyName == n.Property.Name;
                    }
                }
            }

            void Command(PropertyInfo property)
            {
                string name = InMarkup(property);
                if (model.handlers.Keys.Any(h => h.name == name))
                {
                    return;
                }
                var argument = ArgumentOf(property.PropertyType) ?? ArgumentOf(property.GetValue(source)?.GetType());
                model.Handler(name, argument == null ? 0 : 1, args =>
                {
                    object parameter = null;
                    if (argument != null && !Scalar.Read(args[0], argument, out parameter))
                    {
                        throw new InvalidCastException($"{name}({args[0]}): {property.Name} takes a {argument.Name}");
                    }
                    var command = (ICommand)property.GetValue(source);
                    if (command != null && command.CanExecute(parameter))
                    {
                        command.Execute(parameter);
                    }
                });
            }

            /// <summary>The <c>T</c> of a command that's a <c>Command&lt;T&gt;</c>, or null.</summary>
            static Type ArgumentOf(Type type)
            {
                for (var t = type; t != null; t = t.BaseType)
                {
                    if (Argument(t) is Type found)
                    {
                        return found;
                    }
                }
                if (type != null)
                {
                    foreach (var t in type.GetInterfaces())
                    {
                        if (Argument(t) is Type found)
                        {
                            return found;
                        }
                    }
                }
                return null;

                static Type Argument(Type t) =>
                    t.IsGenericType && typeof(ICommand).IsAssignableFrom(t) && t.GetGenericArguments() is { Length: 1 } one
                        ? one[0]
                        : null;
            }

            static IEnumerable<PropertyInfo> Readable(Type type)
            {
                var seen = new HashSet<string>();
                foreach (var p in type.GetProperties(BindingFlags.Public | BindingFlags.Instance))
                {
                    // One that hides a base class's comes first.
                    if (p.GetMethod != null && p.GetMethod.IsPublic && p.GetIndexParameters().Length == 0 && seen.Add(p.Name))
                    {
                        yield return p;
                    }
                }
            }

            /// <summary>
            /// The properties markup can read of a <paramref name="type"/>: none in a list of plain values, and null where it
            /// has nothing to read.
            /// </summary>
            static PropertyInfo[] Fields(Type type)
            {
                if (Scalar.Is(type))
                {
                    return Array.Empty<PropertyInfo>();
                }
                string space = type.Namespace ?? string.Empty;
                if (space == "System" || space.StartsWith("System.", StringComparison.Ordinal))
                {
                    return null;
                }
                var fields = new List<PropertyInfo>();
                foreach (var p in Readable(type))
                {
                    if (Scalar.Is(p.PropertyType))
                    {
                        fields.Add(p);
                    }
                }
                return fields.Count == 0 ? null : fields.ToArray();
            }

            static string InMarkup(PropertyInfo property) =>
                char.ToLowerInvariant(property.Name[0]) + property.Name.Substring(1);

            /// <summary>A property, by its name in markup.</summary>
            abstract class Named
            {
                protected readonly Follower Of;
                public readonly PropertyInfo Property;
                protected readonly string Name;
                /// <summary>Whether it's to be read again. It is at first.</summary>
                public bool Changed = true;

                protected Named(Follower of, PropertyInfo property)
                {
                    Of = of;
                    Property = property;
                    Name = InMarkup(property);
                }

                /// <summary>Gives the page what changed: all of it, where the property did.</summary>
                public abstract void Show(bool changed);

                public bool IsNamed(string name) => Name == name;

                /// <summary>Takes what was typed in a field of it, or of one of its items.</summary>
                public virtual void TakeEdit(Origin from, ModelValue typed)
                {
                }

                /// <summary>Sets a property, or says false where it can't be or that's no value of its type.</summary>
                protected static bool Set(PropertyInfo property, object of, ModelValue typed)
                {
                    if (of == null || property.SetMethod == null || !property.SetMethod.IsPublic
                        || !Scalar.Read(typed, property.PropertyType, out object value))
                    {
                        return false;
                    }
                    try
                    {
                        property.SetValue(of, value);
                    }
                    catch (TargetInvocationException e) when (e.InnerException != null)
                    {
                        ExceptionDispatchInfo.Capture(e.InnerException).Throw();
                    }
                    return true;
                }

                /// <summary>Stops listening to what the property has.</summary>
                public virtual void Leave()
                {
                }
            }

            sealed class Value : Named
            {
                /// <summary>What the page was last given, or gave.</summary>
                ModelValue known;

                public Value(Follower of, PropertyInfo property) : base(of, property)
                {
                }

                public override void Show(bool changed)
                {
                    if (changed)
                    {
                        known = Scalar.Of(Property, Of.source);
                        Of.model.Set(Name, known);
                    }
                }

                public void TakeTyped()
                {
                    if (Property.SetMethod == null || !Property.SetMethod.IsPublic || Of.model.Is(Name, known, out var typed))
                    {
                        return;
                    }
                    known = typed;
                    if (!Set(Property, Of.source, typed))
                    {
                        return;
                    }
                    if (!Scalar.Of(Property, Of.source).Equals(typed))
                    {
                        // The property made something else of it, which the page shows too.
                        lock (Of.changes)
                        {
                            Changed = true;
                        }
                    }
                }
            }

            sealed class Record : Named
            {
                readonly (PropertyInfo property, string name)[] fields;
                INotifyPropertyChanged heard;

                public Record(Follower of, PropertyInfo property, PropertyInfo[] fields) : base(of, property) =>
                    this.fields = Array.ConvertAll(fields, f => (f, InMarkup(f)));

                public override void Show(bool changed)
                {
                    if (!changed)
                    {
                        return;
                    }
                    object record = Property.GetValue(Of.source);
                    if (!ReferenceEquals(record, heard))
                    {
                        Leave();
                        heard = record as INotifyPropertyChanged;
                        if (heard != null)
                        {
                            heard.PropertyChanged += Heard;
                        }
                    }
                    Of.model.SetRecord(Name, Array.ConvertAll(fields, f => (f.name, Scalar.Of(f.property, record))));
                }

                public override void TakeEdit(Origin from, ModelValue typed)
                {
                    int f = Array.FindIndex(fields, x => x.name == from.Field);
                    object record = f < 0 ? null : Property.GetValue(Of.source);
                    bool copy = record is ValueType;
                    if (copy && (Property.SetMethod == null || !Property.SetMethod.IsPublic)
                        || !Set(fields[Math.Max(f, 0)].property, record, typed))
                    {
                        return;
                    }
                    if (copy)
                    {
                        Property.SetValue(Of.source, record);
                    }
                    if (!Scalar.Of(fields[f].property, record).Equals(typed))
                    {
                        lock (Of.changes)
                        {
                            Changed = true;
                        }
                    }
                }

                void Heard(object sender, PropertyChangedEventArgs e)
                {
                    lock (Of.changes)
                    {
                        Changed = true;
                    }
                }

                public override void Leave()
                {
                    if (heard != null)
                    {
                        heard.PropertyChanged -= Heard;
                        heard = null;
                    }
                }
            }

            sealed class Rows : Named
            {
                /// <summary>None in a list of plain values.</summary>
                readonly (string name, Func<object, ModelValue> read)[] fields;
                readonly PropertyInfo[] properties;
                readonly List<object> rows = new List<object>();
                /// <summary>The items that said they changed.</summary>
                HashSet<object> changedRows = new HashSet<object>(Same.One);
                /// <summary>Those of them being shown, while other threads may add to the ones that changed since.</summary>
                HashSet<object> stale = new HashSet<object>(Same.One);
                INotifyCollectionChanged heard;

                public Rows(Follower of, PropertyInfo property, PropertyInfo[] fields) : base(of, property)
                {
                    properties = fields;
                    this.fields = Array.ConvertAll<PropertyInfo, (string, Func<object, ModelValue>)>(
                        fields, f => (InMarkup(f), row => Scalar.Of(f, row)));
                }

                public override void TakeEdit(Origin from, ModelValue typed)
                {
                    if (from.Row >= rows.Count)
                    {
                        return;
                    }
                    // The very item, wherever the collection has it by now.
                    object row = rows[from.Row];
                    int f = Array.FindIndex(fields, x => x.name == from.Field);
                    bool plain = fields.Length == 0, copy = plain || row is ValueType;
                    var list = copy ? Property.GetValue(Of.source) as IList : null;
                    object value = null;
                    // One that's a copy is put back in its place, if it's still there.
                    if (copy && (list == null || list.IsReadOnly || from.Row >= list.Count || !Equals(list[from.Row], row))
                        || (plain
                            ? !Scalar.Read(typed, row?.GetType() ?? typeof(string), out value)
                            : f < 0 || !Set(properties[f], row, typed)))
                    {
                        return;
                    }
                    lock (Of.changes)
                    {
                        if (copy)
                        {
                            Changed = true;
                        }
                        else if (!Scalar.Of(properties[f], row).Equals(typed))
                        {
                            changedRows.Add(row);
                        }
                    }
                    if (copy)
                    {
                        list[from.Row] = plain ? value : row;
                    }
                }

                /// <summary>What a collection is of: null when it doesn't say.</summary>
                public static Type ItemsOf(Type type)
                {
                    if (type.IsGenericType && type.GetGenericTypeDefinition() == typeof(IEnumerable<>))
                    {
                        return type.GetGenericArguments()[0];
                    }
                    foreach (var i in type.GetInterfaces())
                    {
                        if (i.IsGenericType && i.GetGenericTypeDefinition() == typeof(IEnumerable<>))
                        {
                            return i.GetGenericArguments()[0];
                        }
                    }
                    return null;
                }

                public override void Show(bool changed)
                {
                    if (changed)
                    {
                        All();
                        return;
                    }
                    lock (Of.changes)
                    {
                        if (changedRows.Count == 0)
                        {
                            return;
                        }
                        (stale, changedRows) = (changedRows, stale);
                    }
                    try
                    {
                        for (int i = 0; i < rows.Count; i++)
                        {
                            bool show = stale.Contains(rows[i]);
                            for (int f = 0; show && f < fields.Length; f++)
                            {
                                Of.model.SetListValue(Name, i, fields[f].name, fields[f].read(rows[i]));
                            }
                        }
                    }
                    finally
                    {
                        stale.Clear();
                    }
                }

                void All()
                {
                    var items = (IEnumerable)Property.GetValue(Of.source);
                    Leave();
                    heard = items as INotifyCollectionChanged;
                    if (heard != null)
                    {
                        heard.CollectionChanged += Heard;
                    }
                    if (items != null)
                    {
                        foreach (object row in items)
                        {
                            rows.Add(row);
                            if (row is INotifyPropertyChanged notifies)
                            {
                                notifies.PropertyChanged += HeardRow;
                            }
                        }
                    }
                    if (fields.Length > 0)
                    {
                        Of.model.SetList(Name, rows, fields);
                    }
                    else
                    {
                        Of.model.SetList(Name, rows.ConvertAll(row => Scalar.Of(row, null)));
                    }
                }

                void Heard(object sender, NotifyCollectionChangedEventArgs e)
                {
                    lock (Of.changes)
                    {
                        Changed = true;
                    }
                }

                void HeardRow(object sender, PropertyChangedEventArgs e)
                {
                    lock (Of.changes)
                    {
                        changedRows.Add(sender);
                    }
                }

                public override void Leave()
                {
                    if (heard != null)
                    {
                        heard.CollectionChanged -= Heard;
                        heard = null;
                    }
                    foreach (object row in rows)
                    {
                        if (row is INotifyPropertyChanged notifies)
                        {
                            notifies.PropertyChanged -= HeardRow;
                        }
                    }
                    rows.Clear();
                    lock (Of.changes)
                    {
                        changedRows.Clear();
                    }
                }
            }

            /// <summary>Compares items by which they are, whatever they call equal.</summary>
            sealed class Same : IEqualityComparer<object>
            {
                public static readonly Same One = new Same();

                bool IEqualityComparer<object>.Equals(object a, object b) => ReferenceEquals(a, b);

                int IEqualityComparer<object>.GetHashCode(object o) => RuntimeHelpers.GetHashCode(o);
            }
        }
    }
}
