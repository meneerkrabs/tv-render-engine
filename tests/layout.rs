use tv_render_engine::*;

#[test]
fn the_measure_key_is_stable_and_tells_strings_apart() {
    assert_eq!(measure_key("Sample"), measure_key("Sample"));
    assert_ne!(measure_key("Sample"), measure_key("Samplf"));
    assert_ne!(measure_key(""), measure_key(" "));
    assert_eq!(measure_key(""), 0xcbf2_9ce4_8422_2325);
}

#[test]
fn primary_baseline_and_actual_advances() {
    let mut positions = Vec::new();
    let size = draw_runs(
        &mut positions,
        &["A", "→", "b"],
        (-4, 10),
        7,
        |_, run| match run {
            "A" => Some(7),
            "→" => Some(11),
            _ => None,
        },
        |out, run, x, y| {
            out.push((x, y));
            if run == "→" {
                (6, 13)
            } else {
                (4, 9)
            }
        },
    );
    assert_eq!(positions, [(-4, 10), (0, 6), (6, 10)]);
    assert_eq!(size, (14, 13));
}

#[test]
fn missing_primary_uses_tallest_available_ascent() {
    let mut positions = vec![];
    draw_runs(
        &mut positions,
        &["a", "b", "c"],
        (0, 3),
        0,
        |_, run| match run {
            "a" => Some(3),
            "b" => None,
            _ => Some(8),
        },
        |out, _, _, y| {
            out.push(y);
            (1, 2)
        },
    );
    assert_eq!(positions, [8, 3, 3]);
    assert_eq!(
        draw_runs(
            &mut (),
            &["x"],
            (0, 1),
            -1,
            |_, _| None,
            |_, _, _, y| (1, y)
        ),
        (1, 1)
    );
    assert_eq!(
        draw_runs(
            &mut (),
            &[],
            (0, 0),
            0,
            |_, _| panic!(),
            |_, _, _, _| panic!()
        ),
        (0, 0)
    );
}

#[test]
fn measurement_skips_unavailable_runs() {
    assert_eq!(
        measure_runs(["a", "b", "c"], |r| match r {
            "a" => Some((2, 8)),
            "b" => None,
            _ => Some((5, 3)),
        }),
        (7, 8)
    );
    assert_eq!(measure_runs([], |_| panic!()), (0, 0));
}

#[test]
fn scaling_clamps_rounds_and_respects_cutoff() {
    for v in [0.5, f32::INFINITY, f32::NEG_INFINITY, f32::NAN] {
        assert_eq!(text_scale(v), 1.0);
    }
    assert_eq!(text_scale(2.0), 1.5);
    assert_eq!(scaled_px(21, 1.5, 21), 32);
    assert_eq!(scaled_px(22, 1.5, 21), 22);
    assert_eq!(scaled_px(u32::MAX, 1.0, u32::MAX), u32::MAX);
}

#[test]
fn eviction_releases_stale_handles_once_only_over_budget() {
    let mut cache = std::collections::HashMap::from([(1, (17, 5, 6, 2)), (2, (18, 3, 4, 3))]);
    let mut freed = vec![];
    assert_eq!(evict_stale(&mut cache, 2, 3, |_| panic!()), 0);
    assert_eq!(evict_stale(&mut cache, 1, 3, |h| freed.push(h)), 1);
    assert_eq!(freed, [17]);
    assert_eq!(cache[&2].0, 18);
    assert_eq!(evict_stale(&mut cache, 0, 3, |_| panic!()), 0);
    assert_eq!(evict_stale(&mut cache, 0, 4, |h| freed.push(h)), 1);
    assert_eq!(freed, [17, 18]);
    assert!(cache.is_empty());
}
