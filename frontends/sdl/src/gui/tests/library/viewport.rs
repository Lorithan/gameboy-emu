//! #139: the library lays out only the cards in view (docs/tasks/GUI.md,
//! "#139 decisions" 2 and "#139 test contract"). Written ahead of
//! implementation; wired in with `mod viewport;` at the end of
//! `gui/tests/library.rs`.
//!
//! - The list is a `ScrollArea::show_viewport`; each card keeps its height
//!   from its line count, so only the cards that overlap the view are laid
//!   out, whatever the list's length.
//! - While a game has the focus, the library moves Up and Down itself from
//!   its focused game (`library_game`), to the previous or next playable game.
//!   It scrolls that game wholly into view and focuses it when it is drawn.
//! - Moving from `library_game`, not egui's focus, matters once the wheel has
//!   scrolled the focused game out of view: egui drops the focus of a widget
//!   that isn't laid out.
//!
//! Every list here mixes one-line and two-line cards, and every seventh game
//! is greyed. "In view" means the focused widget's rect lies inside the clip
//! rect of the list it is drawn in, and its game's name is drawn inside it.
//! A scroll into view may be animated: the checks wait for it, up to a second.

use std::{
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};

use sdl3::{
    event::Event,
    keyboard::Scancode::{Down, Return, Up},
    mouse::{MouseState, MouseWheelDirection},
};

use super::{Home, launch, path, scanned};
use crate::library::{Game, Library, Unplayable};

/// The `i`th game of the mixed lists: two lines for every third game and the
/// greyed ones.
fn mixed_game(i: usize) -> Game {
    Game {
        path: path(&name(i)),
        name: name(i),
        folder: i
            .is_multiple_of(3)
            .then(|| PathBuf::from(r"Homebrew\Puzzle")),
        unplayable: (i % 7 == 6).then_some(Unplayable::ColorOnly),
    }
}

fn name(i: usize) -> String {
    format!("Game {i:04}")
}

fn playable(i: usize) -> bool {
    i % 7 != 6
}

fn mixed(count: usize) -> Library {
    scanned((0..count).map(mixed_game).collect())
}

/// Draws one frame and gives its output.
fn draw(home: &mut Home) -> egui::FullOutput {
    let (mut output, _) = home.gui.run(
        home.size,
        crate::gui::View::Library {
            library: &home.library,
            scanning: home.scanning.as_deref(),
        },
        false,
        Vec::new(),
        &home.settings,
    );
    output.textures_delta.clear();
    output
}

/// Every game name drawn, with its text's rect and the rect it is clipped to.
fn drawn_names(output: &egui::FullOutput) -> Vec<(String, egui::Rect, egui::Rect)> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if is_name(text.galley.text()) => Some((
                text.galley.text().to_owned(),
                text.galley.rect.translate(text.pos.to_vec2()),
                clipped.clip_rect,
            )),
            _ => None,
        })
        .filter(|(_, rect, clip)| clip.intersects(*rect))
        .collect()
}

/// "Game 0123", not a second line such as "Game Boy Color only".
fn is_name(text: &str) -> bool {
    text.strip_prefix("Game ")
        .is_some_and(|n| n.len() == 4 && n.bytes().all(|b| b.is_ascii_digit()))
}

fn is_drawn(output: &egui::FullOutput, name: &str) -> bool {
    drawn_names(output).iter().any(|(n, _, _)| n == name)
}

/// Whether game `i` has the focus and is wholly in view, or why not.
fn check_in_view(home: &Home, output: &egui::FullOutput, i: usize) -> Result<(), String> {
    let ctx = &home.gui.ctx;
    let focused = ctx
        .memory(|memory| memory.focused())
        .ok_or("nothing has the focus")?;
    let card = ctx
        .viewport(|viewport| viewport.prev_pass.widgets.get(focused).map(|w| w.rect))
        .ok_or("the focused widget wasn't laid out")?;
    let name = name(i);
    let (_, text, clip) = drawn_names(output)
        .into_iter()
        .find(|(n, _, _)| *n == name)
        .ok_or_else(|| format!("{name} isn't drawn"))?;
    if !card.expand(0.5).contains_rect(text) {
        return Err(format!(
            "{name} at {text:?} is outside the focused {card:?}"
        ));
    }
    if !clip.expand(0.5).contains_rect(card) {
        return Err(format!(
            "{name}'s card {card:?} isn't wholly inside {clip:?}"
        ));
    }
    Ok(())
}

/// Draws frames until game `i` has the focus and is wholly in view, for up
/// to a second, and fails with the last reason if it never is.
fn assert_in_view(home: &mut Home, i: usize, step: &str) {
    let start = Instant::now();
    loop {
        let output = draw(home);
        match check_in_view(home, &output, i) {
            Ok(()) => return,
            Err(why) if start.elapsed() > Duration::from_secs(1) => {
                panic!("{step}: {}: {why}", name(i))
            }
            Err(_) => thread::sleep(Duration::from_millis(5)),
        }
    }
}

/// Draws frames, as time passes, until `done` holds, for up to a second.
fn draw_until(home: &mut Home, what: &str, done: impl Fn(&egui::FullOutput) -> bool) {
    let start = Instant::now();
    loop {
        let output = draw(home);
        if done(&output) {
            return;
        }
        assert!(start.elapsed() < Duration::from_secs(1), "never {what}");
        thread::sleep(Duration::from_millis(10));
    }
}

/// Draws frames, as time passes, until the wheel's smoothed scroll stops:
/// the top-most name drawn stays put from one frame to the next.
fn wheel_settles(home: &mut Home) {
    let start = Instant::now();
    let mut last = None;
    loop {
        thread::sleep(Duration::from_millis(20));
        let output = draw(home);
        let top = drawn_names(&output)
            .into_iter()
            .map(|(name, rect, _)| (name, rect.top()))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if top.is_some() && top == last {
            return;
        }
        assert!(
            start.elapsed() < Duration::from_secs(2),
            "the wheel never settled"
        );
        last = top;
    }
}

/// The number of widgets laid out in the last frame.
fn widgets(home: &Home) -> usize {
    home.gui.ctx.viewport(|viewport| {
        viewport
            .prev_pass
            .widgets
            .layers()
            .map(|(_, widgets)| widgets.len())
            .sum()
    })
}

/// Moves the mouse over the list and turns the wheel `lines` towards the user.
fn wheel_down(home: &mut Home, lines: f32) {
    let (x, y) = (320.0, 400.0);
    home.gui.push(&Event::MouseMotion {
        timestamp: 0,
        window_id: 1,
        which: 0,
        mousestate: MouseState::from_sdl_state(0),
        x,
        y,
        xrel: 0.0,
        yrel: 0.0,
    });
    home.gui.push(&Event::MouseWheel {
        timestamp: 0,
        window_id: 1,
        which: 0,
        x: 0.0,
        y: -lines,
        direction: MouseWheelDirection::Normal,
        mouse_x: x,
        mouse_y: y,
        integer_x: 0,
        integer_y: -(lines as i32),
    });
}

#[test]
fn the_layout_doesnt_grow_with_the_list() {
    // 147 and 1,470 are both multiples of 21, so their neighbours match.
    let mut counts = Vec::new();
    for (count, middle) in [(300, 147), (3000, 1470)] {
        let mut home = Home::show(mixed(count));
        home.frame();
        let top = widgets(&home);

        home.gui.focus_game(&path(&name(middle)));
        home.frame();
        assert_in_view(&mut home, middle, "scrolled to the middle");
        home.frame();
        counts.push((count, top, widgets(&home)));
    }
    let [(_, small_top, small_middle), (_, large_top, large_middle)] = counts[..] else {
        unreachable!()
    };
    assert!(
        large_top <= small_top + 2,
        "at the top: {large_top} widgets for 3,000 games, {small_top} for 300"
    );
    assert!(
        large_middle <= small_middle + 2,
        "in the middle: {large_middle} widgets for 3,000 games, {small_middle} for 300"
    );
}

#[test]
fn down_reaches_every_playable_game_and_up_comes_back() {
    let count = 300;
    let order: Vec<usize> = (0..count).filter(|&i| playable(i)).collect();
    let mut home = Home::show(mixed(count));
    assert_in_view(&mut home, order[0], "at first");

    for &i in &order[1..] {
        assert_eq!(home.press(Down), None, "Down to {}", name(i));
        assert_in_view(&mut home, i, "Down");
    }
    let last = *order.last().unwrap();
    assert_eq!(home.keys(&[Return]), launch(&name(last)), "the last game");

    for &i in order[..order.len() - 1].iter().rev() {
        assert_eq!(home.press(Up), None, "Up to {}", name(i));
        assert_in_view(&mut home, i, "Up");
    }
    assert_eq!(
        home.keys(&[Return]),
        launch(&name(order[0])),
        "the first game"
    );
}

#[test]
fn focus_game_on_a_far_game_scrolls_it_into_view() {
    let far = 250;
    assert!(playable(far));
    let mut home = Home::show(mixed(300));
    home.gui.focus_game(&path(&name(far)));
    home.frame();
    assert_in_view(&mut home, far, "focus_game");
    assert_eq!(home.keys(&[Return]), launch(&name(far)));
}

#[test]
fn a_rescan_keeps_a_far_focused_game_in_view() {
    let far = 250;
    let mut home = Home::show(mixed(300));
    home.gui.focus_game(&path(&name(far)));
    home.frame();
    assert_in_view(&mut home, far, "before the rescan");

    // Twenty new games at the top push the focused one down.
    let mut games: Vec<Game> = (0..20)
        .map(|i| Game {
            path: PathBuf::from(format!(r"F:\Games\New {i:02}.gb")),
            name: format!("New {i:02}"),
            folder: None,
            unplayable: None,
        })
        .collect();
    games.extend((0..300).map(mixed_game));
    home.library = scanned(games);
    // Two frames for the new list, as a rescan never meets a key at once.
    home.frame();
    home.frame();
    assert_in_view(&mut home, far, "after the rescan");
    assert_eq!(home.keys(&[Return]), launch(&name(far)));
}

#[test]
fn the_wheel_scrolls_the_list() {
    let mut home = Home::show(mixed(300));
    let output = draw(&mut home);
    assert!(is_drawn(&output, &name(0)), "the first card at first");

    wheel_down(&mut home, 10.0);
    draw_until(&mut home, "scrolled past the first card", |output| {
        !is_drawn(output, &name(0))
    });
    let output = draw(&mut home);
    let names = drawn_names(&output);
    assert!(
        names.iter().any(|(n, _, _)| n.as_str() > name(5).as_str()),
        "later cards: {:?}",
        names.iter().map(|(n, _, _)| n).collect::<Vec<_>>()
    );
}

#[test]
fn after_the_wheel_scrolls_the_focused_game_away_down_moves_from_it() {
    let mut home = Home::show(mixed(300));
    assert_in_view(&mut home, 0, "at first");

    wheel_down(&mut home, 20.0);
    draw_until(&mut home, "scrolled past the first card", |output| {
        !is_drawn(output, &name(1))
    });
    wheel_settles(&mut home);

    assert_eq!(home.press(Down), None);
    assert_in_view(&mut home, 1, "Down after the wheel");
    assert_eq!(home.keys(&[Return]), launch(&name(1)));
}
