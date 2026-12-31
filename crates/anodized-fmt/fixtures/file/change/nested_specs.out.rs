#[cfg_attr(feature="specs", anodized::spec(requires: true, ensures: |result| result > 0))]
fn first() {}
#[cfg_attr(
    all(feature="specs",not(feature="off")),
    anodized /* path */ :: spec /* fields */ (
        requires: [
            true,
            false,
        ], // keep this
        captures: old = 1,
        ensures: |result| result > old,
    ),
    cfg_attr(feature="extra", spec(pure, total)),
    other::spec(requires:false),
)]
fn second() {}
#[cfg_attr(feature="specs", spec(pure, total), anodized::spec(requires: true))]
fn third() {}
