// A Windows Forms window with a Ruin page in it, drawn by Ruin on the CPU.

using System;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
using System.Windows.Forms;
using Ruin;

sealed class Window : Form
{
    readonly Document page;
    readonly Model model;
    readonly Stopwatch clock = Stopwatch.StartNew();
    readonly Timer timer = new() { Interval = 15 };
    Bitmap drawn;
    byte[] pixels;

    public Window(Document page, Model model, string title, int width, int height)
    {
        this.page = page;
        this.model = model;
        Text = title;
        ClientSize = new Size(LogicalToDeviceUnits(width), LogicalToDeviceUnits(height));
        // The page covers the window: nothing is to be drawn under it.
        SetStyle(ControlStyles.AllPaintingInWmPaint | ControlStyles.UserPaint | ControlStyles.Opaque, true);
        DoubleBuffered = true;
        timer.Tick += (_, _) => Frame();
        timer.Start();
    }

    /// <summary>What happened to the page and the view model since the last, and what's different to look at.</summary>
    void Frame()
    {
        if (ClientSize.Width == 0 || ClientSize.Height == 0)
        {
            return; // minimized
        }
        page.SetTime(clock.Elapsed.TotalSeconds);
        model.TakeEvents();
        model.Flush();
        if (page.Update((uint)ClientSize.Width, (uint)ClientSize.Height, DeviceDpi / 96f) == RuinDamage.None && drawn != null)
        {
            return;
        }
        pixels = page.RenderCpu(out uint width, out uint height, pixels);
        // Ruin's are red, green, blue and alpha, and a Bitmap's blue first.
        for (int i = 0; i < pixels.Length; i += 4)
        {
            (pixels[i], pixels[i + 2]) = (pixels[i + 2], pixels[i]);
        }
        if (drawn?.Width != width || drawn?.Height != height)
        {
            drawn?.Dispose();
            drawn = new Bitmap((int)width, (int)height, PixelFormat.Format32bppRgb);
        }
        var bits = drawn.LockBits(new Rectangle(0, 0, drawn.Width, drawn.Height), ImageLockMode.WriteOnly, drawn.PixelFormat);
        Marshal.Copy(pixels, 0, bits.Scan0, pixels.Length);
        drawn.UnlockBits(bits);
        Invalidate();
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        if (drawn != null)
        {
            e.Graphics.DrawImageUnscaled(drawn, 0, 0);
        }
    }

    protected override void OnMouseMove(MouseEventArgs e) => page.PointerMove(e.X, e.Y);

    protected override void OnMouseLeave(EventArgs e) => page.PointerLeave();

    protected override void OnMouseDown(MouseEventArgs e)
    {
        if (e.Button == MouseButtons.Left)
        {
            page.PointerDown(e.X, e.Y);
        }
    }

    protected override void OnMouseUp(MouseEventArgs e)
    {
        if (e.Button == MouseButtons.Left)
        {
            page.PointerUp(e.X, e.Y);
        }
    }

    protected override void OnMouseWheel(MouseEventArgs e) =>
        page.WheelLines(0, -(float)e.Delta / SystemInformation.MouseWheelScrollDelta);

    protected override void OnDeactivate(EventArgs e) => page.Blur();

    /// <summary>Tab and the arrows are the page's too.</summary>
    protected override bool ProcessDialogKey(Keys keys) => false;

    protected override void OnKeyDown(KeyEventArgs e) => page.Key(KeyName(e.KeyCode), "", RuinPress.Down, Mods(e));

    protected override void OnKeyUp(KeyEventArgs e) => page.Key(KeyName(e.KeyCode), "", RuinPress.Up, Mods(e));

    protected override void OnKeyPress(KeyPressEventArgs e)
    {
        if (!char.IsControl(e.KeyChar))
        {
            page.Text(e.KeyChar.ToString());
        }
    }

    /// <summary>A key by its name on the web.</summary>
    static string KeyName(Keys key) => key switch
    {
        Keys.Left or Keys.Right or Keys.Up or Keys.Down => "Arrow" + key,
        Keys.Enter => "Enter",
        Keys.Back => "Backspace",
        Keys.Space => " ",
        >= Keys.A and <= Keys.Z => key.ToString().ToLowerInvariant(),
        _ => key.ToString(),
    };

    static uint Mods(KeyEventArgs e) => (e.Shift ? RuinNative.RUIN_MOD_SHIFT : 0)
        | (e.Control ? RuinNative.RUIN_MOD_CTRL : 0)
        | (e.Alt ? RuinNative.RUIN_MOD_ALT : 0);

    protected override void Dispose(bool disposing)
    {
        if (disposing)
        {
            timer.Dispose();
            drawn?.Dispose();
        }
        base.Dispose(disposing);
    }
}
