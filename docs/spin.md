# Numeric spin boxes

`spin` combines a numeric text field with increment/decrement arrow buttons. Immediate mode, retained
widgets and the C immediate API use the same `components::SpinControl` behavior and `.sp-spin` theme.
Values use `f64` in Rust and `double` in C. `SpinSpec` specifies the positive step, inclusive bounds and
zero to nine decimal places; infinity can leave either end unbounded. Zero decimal places give integer
formatting. Invalid specifications are rejected, rather than reaching a panicking clamp operation.

```rust
let spec = sprig::im::SpinSpec::new(0.25, 0.0, 100.0, 2).unwrap();
ui.spin("Exposure", &mut exposure, spec); // exposure: f64
```

Retained widgets bind a `Var<f64>`:

```rust
let exposure = ui.var(2.5f64);
ui.spin(doc, parent, "Exposure", &exposure, spec);
// ui! also accepts spin("Exposure", exposure, spec).
```

C hosts call `sprig_ui_spin` in their immediate frame callback:

```c
SprigSpinSpec spec = sprig_ui_spin_defaults();
spec.step = 0.25;
spec.min = 0.0;
spec.max = 100.0;
spec.decimals = 2;
SprigUiResponse response = sprig_ui_spin(ui, label, &exposure, spec);
```

The value pointer is borrowed only during the call. `response.changed` reports an input-driven value change;
invalid settings or a nonfinite C input value report a range error without changing that value.

- Arrow buttons step once per activation. Up/Down step once; Shift+Up/Down and PageUp/PageDown step ten times.
  Repeated keyboard events repeat the operation. Home/End and horizontal arrows retain native caret behavior.
- Editing preserves unfinished text, including an initial minus sign. Enter or leaving the field commits a
  finite decimal/scientific number, rounded to the configured precision and clamped to the bounds. Invalid
  input restores the model value. Escape cancels and returns focus to the field for the same user.
- A step first commits valid pending text. If that text is invalid, it steps from the current model value.
  Stepping adds to the current value; it does not snap to an HTML `min`/`step` grid. Overflow saturates.
- Model changes update an idle field immediately. During editing they leave the draft intact; Escape restores
  the latest model value. All users edit the same numeric value, while focus remains per user.

This is a tool component, not an implementation of HTML `input type="number"`, browser form validation or
locale-specific number syntax. Native text selection, clipboard and IME use the existing field implementation.
Pointer-hold repetition, wheel stepping and platform screen-reader integration are not implemented.

Markup hosts can insert `components::SPIN` through `Kit`, resolve its input/button parts with
`SpinControl::from_parts`, feed the controller events using their own `EventCursor`, and call `sync` each UI
update. Equivalent authored markup can use `SpinControl::new` with explicit input/increase/decrease nodes.
The field should be inside `navkeys="app"` so the step keys do not also move focus or scroll its parent.
The markup and theme alone do not install event handlers.

Control state and queued events are retained only for spin boxes. Unchanged values do not format strings or
edit the document, and no timer requests continuous redraws. Removing an immediate widget releases its state;
retained widget handlers, bindings and ticks follow their normal scope lifetime. These are implementation
properties, not cloud performance measurements. See the Numbers panel in `sprig view gallery.rs`.
