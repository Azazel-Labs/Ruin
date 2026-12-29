// A page that stands in the world (PanelDemo.unity): each of its buttons lifts a parcel in front of it. Click one, and drag
// anywhere else to walk around. The parcels hide the page behind them, but for the ghost of its text.

using System.Collections.Generic;
using Ruin;
using Ruin.Unity;
using UnityEngine;
using UnityEngine.InputSystem;
using UnityEngine.Rendering;

public sealed class PanelDemo : MonoBehaviour
{
    static readonly (string id, Color color, float size)[] Parcels =
    {
        ("red", new Color(1, 0.42f, 0.37f), 0.42f), ("gold", new Color(1, 0.77f, 0.3f), 0.34f), ("teal", new Color(0.24f, 0.81f, 0.68f), 0.26f),
    };

    // Unity's own, for the built-in pipeline. The scene has it, or a built game would be without its shader, and what's made
    // here pink: a build has only what a scene or a resource refers to.
    [SerializeField] Material material;

    readonly Dictionary<string, Transform> parcels = new Dictionary<string, Transform>();
    RuinPanel panel;
    Transform around;
    string up = "";
    bool dragging;

    void Awake()
    {
        Make(PrimitiveType.Plane, new Vector3(0, 0, 0), Vector3.one, new Color(0.13f, 0.15f, 0.21f));
        for (int i = 0; i < Parcels.Length; i++)
        {
            (string id, Color color, float size) = Parcels[i];
            Transform parcel = Make(PrimitiveType.Cube, new Vector3(i * 0.75f - 0.75f, size / 2, -0.75f), Vector3.one * size, color);
            parcel.rotation = Quaternion.Euler(0, 20 * i - 14, 0);
            parcels[id] = parcel;
        }
        var light = new GameObject("Light").AddComponent<Light>();
        light.type = LightType.Directional;
        light.intensity = 0.85f;
        light.shadows = LightShadows.Soft;
        light.transform.rotation = Quaternion.Euler(48, 32, 0);
        RenderSettings.ambientLight = new Color(0.2f, 0.24f, 0.36f);

        around = new GameObject("Around").transform;
        var camera = new GameObject("Camera").AddComponent<Camera>();
        camera.tag = "MainCamera";
        camera.transform.SetParent(around);
        camera.transform.position = new Vector3(0, 1.35f, -3);
        camera.transform.LookAt(new Vector3(0, 0.85f, 0));
        camera.clearFlags = CameraClearFlags.SolidColor;
        camera.backgroundColor = new Color(0.07f, 0.1f, 0.17f);
        camera.fieldOfView = 42;
        around.rotation = Quaternion.Euler(0, 24, 0);

        panel = new GameObject("Panel").AddComponent<RuinPanel>();
        panel.transform.position = new Vector3(0, 1.05f, 0);
        panel.page = "Ruin/parcels.html";
        panel.pageSize = new Vector2Int(960, 540);
        panel.width = 2;
        panel.ghost = 0.35f;
        panel.showPointer = false;
        panel.PageEvent += OnPageEvent;
    }

    Transform Make(PrimitiveType shape, Vector3 at, Vector3 size, Color color)
    {
        Transform made = GameObject.CreatePrimitive(shape).transform;
        made.SetParent(transform);
        made.position = at;
        made.localScale = size;
        var look = made.GetComponent<Renderer>();
        if (material != null && GraphicsSettings.currentRenderPipeline == null)
        {
            look.sharedMaterial = material;
        }
        look.material.color = color;
        return made;
    }

    void OnPageEvent(RuinEvent e)
    {
        Document doc = panel.Document;
        if (e.kind != RuinNative.RUIN_EVENT_ACTIVATED)
        {
            return;
        }
        foreach ((string id, _, _) in Parcels)
        {
            if (e.node == doc.Element(id))
            {
                up = up == id ? "" : id;
            }
        }
        foreach ((string id, _, _) in Parcels)
        {
            doc.SetClass(doc.Element(id), "up", id == up);
        }
        doc.SetText(doc.Element("says"), up == "" ? "Pick one" : "Going up");
    }

    void Update()
    {
        foreach ((string id, _, float size) in Parcels)
        {
            Transform parcel = parcels[id];
            Vector3 at = parcel.position;
            at.y = Mathf.Lerp(at.y, size / 2 + (id == up ? 0.55f + 0.03f * Mathf.Sin(Time.time * 2) : 0), 1 - Mathf.Exp(-5 * Time.deltaTime));
            parcel.position = at;
        }
        Point();
    }

    // The mouse, on the panel where nothing stands in front of it, and else on the way around it.
    void Point()
    {
        Mouse mouse = Mouse.current;
        if (mouse == null || panel.Document == null)
        {
            return;
        }
        Ray ray = Camera.main.ScreenPointToRay(mouse.position.ReadValue());
        bool taken = false;
        if (!dragging && panel.Trace(ray, out Vector2 point, out float distance) && !Physics.Raycast(ray, distance))
        {
            panel.PointerMove(point);
            if (mouse.leftButton.wasPressedThisFrame)
            {
                taken = panel.PointerButton(RuinPress.Down);
            }
        }
        else
        {
            panel.PointerLeave();
        }
        if (mouse.leftButton.wasReleasedThisFrame)
        {
            panel.PointerButton(RuinPress.Up);
        }
        dragging = mouse.leftButton.isPressed && (dragging || (mouse.leftButton.wasPressedThisFrame && !taken));
        if (dragging)
        {
            around.Rotate(0, mouse.delta.ReadValue().x * 0.2f, 0);
        }
    }
}
