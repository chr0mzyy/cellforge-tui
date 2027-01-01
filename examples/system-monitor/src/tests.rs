use super::*;
use cellforge_core::*;
use cellforge_terminal::{
    App, AppState, Event, Input, Render, Update,
    input::{KeyCode, KeyCode::*, KeyEvent, KeyModifiers},
};
fn demo() -> Monitor {
    Monitor::new(Config {
        demo: true,
        ..Default::default()
    })
    .unwrap()
}
fn key(m: &mut Monitor, k: KeyCode) -> Update {
    m.update(Event::Input(Input::Key(KeyEvent::new(
        k,
        KeyModifiers::NONE,
    ))))
}
fn screen(m: &Monitor, size: Size) -> String {
    let mut b = Buffer::new(size);
    m.render(&mut b, &AppState::default());
    b.snapshot()
}
#[test]
fn resize_and_boundaries() {
    let mut m = demo();
    m.config.ascii = true;
    let mut renderer = Renderer::new(Size(1, 1));
    let mut out = Recorder::default();
    for size in [
        Size(1, 1),
        Size(39, 12),
        Size(40, 11),
        Size(40, 12),
        Size(41, 13),
        Size(80, 24),
        Size(120, 40),
        Size(160, 50),
        Size(40, 12),
    ] {
        renderer.resize(size);
        for id in 0..6 {
            m.panel = id;
            let frame = renderer.frame(Style::default());
            m.render(frame, &AppState::default());
            let s = frame.snapshot();
            assert!(s.is_ascii());
            let cards = layout::panels(size, id, false);
            if size.0 < 40 || size.1 < 12 {
                assert!(s.starts_with('R'));
                continue;
            }
            assert!(cards.iter().any(|(i, _)| *i == id));
            for (j, (_, r)) in cards.iter().enumerate() {
                assert_eq!(r.intersect(frame.area()), *r);
                for (_, other) in &cards[..j] {
                    let x = r.intersect(*other);
                    assert!(x.2 == 0 || x.3 == 0)
                }
                for y in r.1..r.bottom() {
                    for x in [r.0, r.right() - 1] {
                        assert_eq!(
                            frame.get(Position(x, y)).unwrap().symbol(),
                            if y == r.1 || y == r.bottom() - 1 {
                                "+"
                            } else {
                                "|"
                            }
                        );
                    }
                }
            }
            renderer.present(&mut out).unwrap();
        }
    }
}
#[test]
fn filter_details_and_process_exit() {
    let mut m = demo();
    m.data.tasks[0].name = "界e\u{301}".repeat(90);
    key(&mut m, Char('/'));
    for c in "q st?1".chars() {
        assert!(key(&mut m, Char(c)) == Update::Draw)
    }
    assert!(m.rows.is_empty() && !m.paused && !m.help);
    key(&mut m, Esc);
    key(&mut m, Char('/'));
    key(&mut m, Char('界'));
    key(&mut m, Enter);
    assert_eq!(m.rows, [0]);
    key(&mut m, Enter);
    assert!(screen(&m, Size(40, 12)).contains("界e\u{301}"));
    m.data.tasks[0].id.1 += 1;
    assert!(screen(&m, Size(40, 12)).contains("exited"));
    key(&mut m, Esc);
    assert!(m.details.is_none())
}
#[test]
fn ordering_navigation_and_pause() {
    let mut m = demo();
    key(&mut m, BackTab);
    assert_eq!(m.panel, 5);
    key(&mut m, Tab);
    assert_eq!(m.panel, 0);
    key(&mut m, Char('s'));
    assert_eq!(m.rows[0], 0);
    key(&mut m, Char('r'));
    assert_eq!(m.rows[0], 17);
    key(&mut m, Down);
    assert_eq!(m.offset[2], 1);
    key(&mut m, Char('5'));
    let name = m.interface.clone();
    key(&mut m, Up);
    assert_ne!(name, m.interface);
    let n = m.n;
    key(&mut m, Char(' '));
    assert!(!m.animating());
    m.update(Event::Tick(Duration::from_secs(3)));
    assert_eq!(n, m.n);
    key(&mut m, Char(' '));
    m.update(Event::Tick(Duration::from_secs(4)));
    assert_eq!(n + 1, m.n);
}
#[test]
fn unavailable_metrics() {
    let mut m = demo();
    m.data = Sample::default();
    m.reorder();
    m.data.disks.push(("/".into(), 0, 0));
    let s = screen(&m, Size(120, 40));
    for msg in [
        "No matching",
        "Memory unavailable",
        "Capacity unavailable",
        "No visible",
        "n/a",
    ] {
        assert!(s.contains(msg))
    }
}
#[test]
fn reset_and_bounded_history() {
    let mut m = demo();
    for _ in 0..200 {
        m.refresh(1.)
    }
    assert_eq!(m.history.cpu.len(), 160);
    assert_eq!(m.history.traffic[0].len(), 160);
    m.history
        .record(&m.data, &fixture::sample(0), &m.interface, 1.);
    assert_eq!(m.history.rate, None);
    assert!(m.history.traffic[0].is_empty());
}
#[test]
fn differential_frames() {
    let mut m = demo();
    let mut r = Renderer::new(Size(120, 40));
    let mut out = Recorder::default();
    let mut times = vec![];
    for i in 0..501 {
        m.refresh(1.);
        m.phase = 1.;
        let now = std::time::Instant::now();
        m.render(r.frame(Style::default()), &AppState::default());
        let changed = r.present(&mut out).unwrap();
        if i > 0 {
            times.push(now.elapsed().as_nanos());
            assert!(changed > 0 && changed < 4800)
        }
    }
    m.render(r.frame(Style::default()), &AppState::default());
    assert_eq!(r.present(&mut out).unwrap(), 0);
    times.sort_unstable();
    println!(
        "120x40 nanoseconds mean {} median {} p95 {}",
        times.iter().sum::<u128>() / 500,
        times[249],
        times[474]
    );
}

#[test]
fn selection_tracks_identity_when_load_changes() {
    let mut m = demo();
    key(&mut m, Char('3'));
    key(&mut m, Down);
    let id = m.data.tasks[m.rows[m.offset[2]]].id;
    for _ in 0..10 {
        m.refresh(1.);
        assert_eq!(m.data.tasks[m.rows[m.offset[2]]].id, id)
    }
}
