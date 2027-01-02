// The shop, as a C# app has it: a view model that knows nothing of Ruin or of the page. It would do as well for WPF.

using System;
using System.Collections.ObjectModel;
using System.ComponentModel;
using System.Runtime.CompilerServices;
using System.Windows.Input;

sealed record Item(string Name, int Price);

sealed class ShopModel : INotifyPropertyChanged
{
    string name = "Ada";
    int gold = 25;

    public ShopModel() => Buy = new Command<int>(i =>
    {
        Gold -= Shop[i].Price;
        Shop.RemoveAt(i);
    });

    public event PropertyChangedEventHandler PropertyChanged;

    public string Name
    {
        get => name;
        set => Set(ref name, value);
    }

    public int Gold
    {
        get => gold;
        set => Set(ref gold, value);
    }

    public ObservableCollection<Item> Shop { get; } = new() { new("Lamp", 12), new("Map", 40) };

    public ICommand Buy { get; }

    void Set<T>(ref T field, T value, [CallerMemberName] string property = null)
    {
        field = value;
        PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(property));
    }
}

/// <summary>What the MVVM libraries call a RelayCommand or a DelegateCommand: theirs work too.</summary>
sealed class Command<T> : ICommand
{
    readonly Action<T> execute;

    public Command(Action<T> execute) => this.execute = execute;

    public event EventHandler CanExecuteChanged { add { } remove { } }

    public bool CanExecute(object parameter) => true;

    public void Execute(object parameter) => execute((T)parameter);
}
