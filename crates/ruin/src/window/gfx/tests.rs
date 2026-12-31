
use super::*;

#[test]
fn auto_declines_a_cpu_adapter_only_for_the_software_backend() {
    assert!(declines_cpu_adapter(Renderer::Auto));
    assert!(!declines_cpu_adapter(Renderer::Gpu));
}

#[test]
fn selection_defers_unused_backends_and_preserves_initialization_errors() {
    assert_eq!(
        select(Renderer::Software, || panic!("must not initialize GPU"), || Ok("cpu")),
        Ok("cpu")
    );
    assert_eq!(
        select(
            Renderer::Auto,
            || Some(Ok("gpu")),
            || panic!("must not initialize software")
        ),
        Ok("gpu")
    );
    assert_eq!(select(Renderer::Auto, || None, || Ok("cpu")), Ok("cpu"));
    for cause in ["adapter unavailable", "device unavailable", "surface unavailable"] {
        assert_eq!(
            select(Renderer::Auto, || Some(Err(cause.into())), || Ok("cpu")),
            Ok("cpu")
        );
        assert_eq!(
            select::<()>(
                Renderer::Gpu,
                || Some(Err(cause.into())),
                || panic!("explicit GPU must fail")
            ),
            Err(cause.into())
        );
        assert_eq!(
            select::<()>(
                Renderer::Auto,
                || Some(Err(cause.into())),
                || Err("native surface unavailable".into())
            ),
            Err(format!("{cause}; native surface unavailable"))
        );
    }
    assert!(
        select::<()>(Renderer::Gpu, || None, || panic!("explicit GPU must fail"))
            .unwrap_err()
            .contains("not compiled in")
    );
}
