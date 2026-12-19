use macroquad::prelude::*;

const ITEM_COUNT: usize = 5;
const HEADER_H: f32 = 62.0;
const ITEMS_H: f32 = 54.0;
const FOOTER_H: f32 = 30.0;

#[derive(Clone, Copy)]
struct Level {
    title: &'static str,
    room: usize,
    seconds: f64,
    items: [&'static str; ITEM_COUNT],
    // Coordinates are normalized to the whole illustration, not the window.
    positions: [(f32, f32); ITEM_COUNT],
}

const LEVELS: [Level; 5] = [
    Level {
        title: "СНЕЖНАЯ ГОСТИНАЯ",
        room: 0,
        seconds: 120.0,
        items: ["КЛЮЧ", "ЧАШКА", "КНИГА", "ШИШКА", "ЧАСЫ"],
        positions: [
            (0.735, 0.844),
            (0.421, 0.654),
            (0.557, 0.700),
            (0.190, 0.910),
            (0.817, 0.202),
        ],
    },
    Level {
        title: "ВЕЧЕР У КАМИНА",
        room: 1,
        seconds: 112.0,
        items: ["ЧАШКА", "СНЕЖНЫЙ ШАР", "ЧАСЫ", "МИШКА", "КНИГА"],
        positions: [
            (0.414, 0.651),
            (0.548, 0.622),
            (0.790, 0.205),
            (0.938, 0.600),
            (0.850, 0.850),
        ],
    },
    Level {
        title: "ЗЕРКАЛЬНАЯ КОМНАТА",
        room: 2,
        seconds: 104.0,
        items: ["КЛЮЧ", "ЧАШКА", "КНИГА", "ШИШКА", "ЧАСЫ"],
        positions: [
            (0.265, 0.844),
            (0.579, 0.654),
            (0.443, 0.700),
            (0.810, 0.910),
            (0.183, 0.202),
        ],
    },
    Level {
        title: "ДРУГАЯ СТОРОНА ДОМА",
        room: 3,
        seconds: 96.0,
        items: ["ЧАШКА", "СНЕЖНЫЙ ШАР", "ЧАСЫ", "МИШКА", "КНИГА"],
        positions: [
            (0.586, 0.651),
            (0.452, 0.622),
            (0.210, 0.205),
            (0.062, 0.600),
            (0.150, 0.850),
        ],
    },
    Level {
        title: "ПОСЛЕДНЯЯ ЗАГАДКА",
        room: 4,
        seconds: 90.0,
        items: ["ЧАШКА", "СНЕЖНЫЙ ШАР", "ЧАСЫ", "МИШКА", "КНИГА"],
        positions: [
            (0.414, 0.651),
            (0.548, 0.622),
            (0.790, 0.205),
            (0.938, 0.600),
            (0.850, 0.850),
        ],
    },
];

#[derive(PartialEq, Clone, Copy)]
enum Screen {
    Menu,
    Playing,
    Paused,
    LevelComplete,
    TimeUp,
    UpdateWait,
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Секреты уютного дома".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        window_resizable: true,
        ..Default::default()
    }
}

fn text(font: &Font, value: &str, x: f32, y: f32, size: f32, color: Color) {
    draw_text_ex(
        value,
        x,
        y,
        TextParams {
            font: Some(font),
            font_size: size.clamp(10.0, 72.0) as u16,
            color,
            ..Default::default()
        },
    );
}

fn centered_text(font: &Font, value: &str, cx: f32, y: f32, size: f32, color: Color) {
    let dims = measure_text(value, Some(font), size as u16, 1.0);
    text(font, value, cx - dims.width * 0.5, y, size, color);
}

fn panel(x: f32, y: f32, w: f32, h: f32, fill: Color, edge: Color) {
    draw_rectangle(x, y, w, h, fill);
    draw_rectangle_lines(x, y, w, h, 2.0, edge);
}

fn button(font: &Font, caption: &str, x: f32, y: f32, w: f32, h: f32, hover: bool) {
    let fill = if hover {
        Color::from_rgba(171, 112, 62, 250)
    } else {
        Color::from_rgba(111, 69, 43, 245)
    };
    panel(x, y, w, h, fill, Color::from_rgba(255, 213, 139, 255));
    centered_text(font, caption, x + w * 0.5, y + h * 0.64, (h * 0.34).min(24.0), WHITE);
}

fn fit_rect(texture: &Texture2D, width: f32, height: f32) -> Rect {
    let scale = (width / texture.width()).min(height / texture.height());
    let draw_w = texture.width() * scale;
    let draw_h = texture.height() * scale;
    Rect::new((width - draw_w) * 0.5, (height - draw_h) * 0.5, draw_w, draw_h)
}

fn draw_room(texture: &Texture2D, w: f32, h: f32) -> Rect {
    clear_background(Color::from_rgba(28, 19, 16, 255));
    let rect = fit_rect(texture, w, h);
    draw_texture_ex(
        texture,
        rect.x,
        rect.y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(rect.w, rect.h)),
            ..Default::default()
        },
    );
    rect
}

fn inside(point: Vec2, center: Vec2, radius: f32) -> bool {
    point.distance(center) <= radius
}

fn pointer_pressed() -> Option<Vec2> {
    if is_mouse_button_pressed(MouseButton::Left) {
        let (x, y) = mouse_position();
        return Some(vec2(x, y));
    }
    for touch in touches() {
        if touch.phase == TouchPhase::Started {
            return Some(touch.position);
        }
    }
    None
}

fn item_center(scene: Rect, position: (f32, f32)) -> Vec2 {
    vec2(scene.x + position.0 * scene.w, scene.y + position.1 * scene.h)
}

fn draw_sparkles(w: f32, h: f32, now: f64) {
    for i in 0..22 {
        let seed = i as f32;
        let x = (seed * 83.71 + (now as f32 * (11.0 + seed % 4.0)).sin() * 18.0)
            .rem_euclid(w.max(1.0));
        let y = (seed * 47.31 + (now as f32 * (8.0 + seed % 3.0)).cos() * 15.0)
            .rem_euclid(h.max(1.0));
        let alpha = (0.18 + (now as f32 * 2.0 + seed).sin().abs() * 0.35).min(0.58);
        draw_circle(x, y, 1.2 + (seed % 3.0) * 0.55, Color::new(1.0, 0.82, 0.48, alpha));
    }
}

fn draw_header(font: &Font, level: &Level, level_index: usize, found: &[bool; ITEM_COUNT], remaining: f64, hints: u8, w: f32) {
    draw_rectangle(0.0, 0.0, w, HEADER_H, Color::from_rgba(38, 23, 20, 230));
    draw_rectangle(0.0, HEADER_H - 2.0, w, 2.0, Color::from_rgba(225, 175, 105, 235));

    // Pause button
    draw_circle(34.0, 31.0, 23.0, Color::from_rgba(117, 69, 43, 255));
    draw_circle_lines(34.0, 31.0, 23.0, 2.0, GOLD);
    draw_rectangle(27.0, 21.0, 5.0, 20.0, WHITE);
    draw_rectangle(36.0, 21.0, 5.0, 20.0, WHITE);

    // Score
    draw_circle(79.0, 31.0, 15.0, GOLD);
    draw_circle_lines(79.0, 31.0, 15.0, 2.0, Color::from_rgba(255, 244, 180, 255));
    text(font, &format!("{} / {}", found.iter().filter(|&&v| v).count(), ITEM_COUNT), 101.0, 40.0, 22.0, WHITE);

    let title = format!("УРОВЕНЬ {}  •  {}", level_index + 1, level.title);
    centered_text(font, &title, w * 0.47, 39.0, 21.0, Color::from_rgba(255, 231, 188, 255));

    // Hint button
    let hint_x = w - 305.0;
    panel(hint_x, 10.0, 112.0, 42.0, Color::from_rgba(102, 65, 43, 245), GOLD);
    centered_text(font, &format!("ПОДСКАЗКА  {}", hints), hint_x + 56.0, 37.0, 15.0, WHITE);

    // Timer
    let timer_color = if remaining < 20.0 { Color::from_rgba(255, 124, 101, 255) } else { WHITE };
    panel(w - 177.0, 10.0, 160.0, 42.0, Color::from_rgba(61, 39, 32, 245), GOLD);
    centered_text(font, &format!("{:02}:{:02}", remaining as u32 / 60, remaining as u32 % 60), w - 97.0, 38.0, 23.0, timer_color);
}

fn draw_item_cards(font: &Font, level: &Level, found: &[bool; ITEM_COUNT], w: f32) {
    let y = HEADER_H + 8.0;
    let gap = 7.0;
    let card_w = (w - 24.0 - gap * (ITEM_COUNT as f32 - 1.0)) / ITEM_COUNT as f32;
    for i in 0..ITEM_COUNT {
        let x = 12.0 + i as f32 * (card_w + gap);
        let fill = if found[i] {
            Color::from_rgba(48, 101, 72, 218)
        } else {
            Color::from_rgba(55, 37, 31, 220)
        };
        panel(x, y, card_w, 38.0, fill, if found[i] { Color::from_rgba(147, 220, 158, 255) } else { Color::from_rgba(214, 166, 105, 245) });
        let caption = if found[i] { format!("✓ {}", level.items[i]) } else { level.items[i].to_owned() };
        let mut size = 17.0;
        while size > 11.0 && measure_text(&caption, Some(font), size as u16, 1.0).width > card_w - 12.0 {
            size -= 1.0;
        }
        centered_text(font, &caption, x + card_w * 0.5, y + 25.0, size, WHITE);
    }
}

fn reset_level(found: &mut [bool; ITEM_COUNT], found_at: &mut [f64; ITEM_COUNT], started_at: &mut f64, paused_total: &mut f64, hints: &mut u8, hint_index: &mut Option<usize>, hint_until: &mut f64) {
    *found = [false; ITEM_COUNT];
    *found_at = [0.0; ITEM_COUNT];
    *started_at = get_time();
    *paused_total = 0.0;
    *hints = 3;
    *hint_index = None;
    *hint_until = 0.0;
}

#[macroquad::main(window_conf)]
async fn main() {
    macroquad::file::set_pc_assets_folder("assets");
    let mut rooms = Vec::new();
    for i in 1..=5 {
        let path = format!("room{i}.png");
        let texture = load_texture(&path)
            .await
            .unwrap_or_else(|e| panic!("Не удалось загрузить {path}: {e}"));
        texture.set_filter(FilterMode::Linear);
        rooms.push(texture);
    }

    let font = load_ttf_font("font.ttf").await.unwrap_or_else(|e| {
        panic!("Не найден или не читается assets/font.ttf. Скопируй C:\\Windows\\Fonts\\segoeuib.ttf в assets\\font.ttf. Ошибка: {e}")
    });

    let mut screen = Screen::Menu;
    let mut level_index = 0usize;
    let mut found = [false; ITEM_COUNT];
    let mut found_at = [0.0f64; ITEM_COUNT];
    let mut started_at = get_time();
    let mut paused_at = 0.0f64;
    let mut paused_total = 0.0f64;
    let mut hints = 3u8;
    let mut hint_index: Option<usize> = None;
    let mut hint_until = 0.0f64;
    let mut toast = String::from("Осмотри комнату и найди все предметы!");
    let mut toast_until = get_time() + 4.0;
    let mut transition_started = get_time();

    loop {
        let w = screen_width();
        let h = screen_height();
        let now = get_time();
        let level = LEVELS[level_index];
        let room = &rooms[level.room];
        let scene = draw_room(room, w, h);
        draw_sparkles(w, h, now);

        let effective_now = if screen == Screen::Paused { paused_at } else { now };
        let elapsed = effective_now - started_at - paused_total;
        let remaining = (level.seconds - elapsed).max(0.0);
        let found_count = found.iter().filter(|&&v| v).count();

        if screen == Screen::Playing && remaining <= 0.0 && found_count < ITEM_COUNT {
            screen = Screen::TimeUp;
            transition_started = now;
        }
        if screen == Screen::Playing && found_count == ITEM_COUNT {
            screen = if level_index == LEVELS.len() - 1 { Screen::UpdateWait } else { Screen::LevelComplete };
            transition_started = now;
        }

        match screen {
            Screen::Menu => {
                draw_rectangle(0.0, 0.0, w, h, Color::from_rgba(25, 16, 14, 125));
                let panel_w = (w * 0.66).min(700.0);
                let panel_h = 300.0;
                let px = (w - panel_w) * 0.5;
                let py = (h - panel_h) * 0.5;
                panel(px, py, panel_w, panel_h, Color::from_rgba(43, 26, 22, 238), Color::from_rgba(247, 195, 115, 255));
                centered_text(&font, "СЕКРЕТЫ УЮТНОГО ДОМА", w * 0.5, py + 72.0, 34.0, Color::from_rgba(255, 221, 155, 255));
                centered_text(&font, "Пять уютных испытаний на внимательность", w * 0.5, py + 112.0, 19.0, WHITE);
                centered_text(&font, "Найди спрятанные вещи до окончания времени", w * 0.5, py + 146.0, 17.0, Color::from_rgba(235, 213, 188, 255));
                let bx = w * 0.5 - 145.0;
                let by = py + 190.0;
                button(&font, "НАЧАТЬ ИГРУ", bx, by, 290.0, 58.0, (now * 2.0).sin() > 0.0);
                centered_text(&font, "Управление: мышь или касание экрана", w * 0.5, py + 280.0, 14.0, Color::from_rgba(227, 203, 174, 255));
            }
            Screen::Playing => {
                draw_header(&font, &level, level_index, &found, remaining, hints, w);
                draw_item_cards(&font, &level, &found, w);

                // Selected-item feedback: rings and a short floating +100 animation.
                for i in 0..ITEM_COUNT {
                    if found[i] {
                        let center = item_center(scene, level.positions[i]);
                        let age = now - found_at[i];
                        if age < 1.1 {
                            let radius = 23.0 + age as f32 * 34.0;
                            let alpha = (1.0 - age as f32 / 1.1).max(0.0);
                            draw_circle_lines(center.x, center.y, radius, 3.0, Color::new(1.0, 0.86, 0.35, alpha));
                            text(&font, "+100", center.x - 20.0, center.y - 28.0 - age as f32 * 26.0, 17.0, Color::new(1.0, 0.92, 0.55, alpha));
                        }
                    }
                }

                // A gentle pulsing hint ring around the next item.
                if now < hint_until {
                    if let Some(i) = hint_index {
                        let center = item_center(scene, level.positions[i]);
                        let pulse = 25.0 + (now as f32 * 6.0).sin().abs() * 9.0;
                        draw_circle_lines(center.x, center.y, pulse, 4.0, Color::from_rgba(255, 233, 110, 245));
                        draw_circle(center.x, center.y, 5.0, Color::from_rgba(255, 237, 130, 120));
                    }
                }

                // Small message bar is kept below the play area so it never covers targets.
                if now < toast_until {
                    draw_rectangle(0.0, h - FOOTER_H, w, FOOTER_H, Color::from_rgba(38, 23, 20, 185));
                    centered_text(&font, &toast, w * 0.5, h - 9.0, 15.0, Color::from_rgba(255, 230, 190, 255));
                }

                if let Some(point) = pointer_pressed() {
                    let pause_center = vec2(34.0, 31.0);
                    let hint_rect = Rect::new(w - 305.0, 10.0, 112.0, 42.0);
                    if inside(point, pause_center, 27.0) {
                        screen = Screen::Paused;
                        paused_at = now;
                    } else if hint_rect.contains(point) && hints > 0 {
                        if let Some(i) = found.iter().position(|&v| !v) {
                            hints -= 1;
                            hint_index = Some(i);
                            hint_until = now + 3.0;
                            toast = format!("Подсказка: ищи «{}»", level.items[i]);
                            toast_until = now + 3.0;
                        }
                    } else if point.y > HEADER_H + ITEMS_H + 5.0 && point.y < h - FOOTER_H {
                        let radius = (w.min(h) * (0.043 - level_index as f32 * 0.003)).max(18.0);
                        for i in 0..ITEM_COUNT {
                            if !found[i] {
                                let center = item_center(scene, level.positions[i]);
                                if inside(point, center, radius) {
                                    found[i] = true;
                                    found_at[i] = now;
                                    hint_index = None;
                                    toast = format!("Прекрасно! Найдено: {}  •  +100 очков", level.items[i]);
                                    toast_until = now + 2.5;
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            Screen::Paused => {
                draw_header(&font, &level, level_index, &found, remaining, hints, w);
                draw_item_cards(&font, &level, &found, w);
                draw_rectangle(0.0, 0.0, w, h, Color::from_rgba(15, 11, 10, 175));
                let pw = 440.0;
                let px = (w - pw) * 0.5;
                let py = h * 0.30;
                panel(px, py, pw, 285.0, Color::from_rgba(45, 28, 23, 248), GOLD);
                centered_text(&font, "ПАУЗА", w * 0.5, py + 65.0, 40.0, Color::from_rgba(255, 226, 176, 255));
                button(&font, "ПРОДОЛЖИТЬ", w * 0.5 - 145.0, py + 100.0, 290.0, 54.0, false);
                button(&font, "В МЕНЮ", w * 0.5 - 145.0, py + 174.0, 290.0, 48.0, false);
                if let Some(point) = pointer_pressed() {
                    if Rect::new(w * 0.5 - 145.0, py + 100.0, 290.0, 54.0).contains(point) {
                        paused_total += now - paused_at;
                        screen = Screen::Playing;
                    } else if Rect::new(w * 0.5 - 145.0, py + 174.0, 290.0, 48.0).contains(point) {
                        screen = Screen::Menu;
                    }
                }
            }
            Screen::LevelComplete => {
                draw_header(&font, &level, level_index, &found, remaining, hints, w);
                draw_item_cards(&font, &level, &found, w);
                draw_rectangle(0.0, 0.0, w, h, Color::from_rgba(16, 12, 10, 165));
                let pw = 520.0;
                let px = (w - pw) * 0.5;
                let py = h * 0.30;
                panel(px, py, pw, 285.0, Color::from_rgba(49, 30, 23, 250), GOLD);
                centered_text(&font, "УРОВЕНЬ ПРОЙДЕН!", w * 0.5, py + 68.0, 36.0, GOLD);
                centered_text(&font, "Все предметы найдены!", w * 0.5, py + 111.0, 22.0, WHITE);
                centered_text(&font, "Звезда за внимательность уже твоя", w * 0.5, py + 147.0, 17.0, Color::from_rgba(242, 219, 190, 255));
                button(&font, "СЛЕДУЮЩИЙ УРОВЕНЬ", w * 0.5 - 170.0, py + 185.0, 340.0, 58.0, (now * 2.0).sin() > 0.0);
                if let Some(point) = pointer_pressed() {
                    if Rect::new(w * 0.5 - 170.0, py + 185.0, 340.0, 58.0).contains(point) {
                        level_index = (level_index + 1).min(LEVELS.len() - 1);
                        reset_level(&mut found, &mut found_at, &mut started_at, &mut paused_total, &mut hints, &mut hint_index, &mut hint_until);
                        transition_started = now;
                        toast = String::from("Новый уровень! Осмотрись внимательно.");
                        toast_until = now + 3.0;
                        screen = Screen::Playing;
                    }
                }
            }
            Screen::TimeUp => {
                draw_header(&font, &level, level_index, &found, 0.0, hints, w);
                draw_item_cards(&font, &level, &found, w);
                draw_rectangle(0.0, 0.0, w, h, Color::from_rgba(15, 10, 9, 180));
                let pw = 500.0;
                let px = (w - pw) * 0.5;
                let py = h * 0.31;
                panel(px, py, pw, 270.0, Color::from_rgba(48, 28, 23, 250), GOLD);
                centered_text(&font, "ВРЕМЯ ВЫШЛО", w * 0.5, py + 70.0, 37.0, Color::from_rgba(255, 174, 125, 255));
                centered_text(&font, "Ничего страшного — попробуем ещё раз", w * 0.5, py + 115.0, 18.0, WHITE);
                button(&font, "ПОВТОРИТЬ УРОВЕНЬ", w * 0.5 - 165.0, py + 165.0, 330.0, 58.0, (now * 2.0).sin() > 0.0);
                if let Some(point) = pointer_pressed() {
                    if Rect::new(w * 0.5 - 165.0, py + 165.0, 330.0, 58.0).contains(point) {
                        reset_level(&mut found, &mut found_at, &mut started_at, &mut paused_total, &mut hints, &mut hint_index, &mut hint_until);
                        transition_started = now;
                        screen = Screen::Playing;
                    }
                }
            }
            Screen::UpdateWait => {
                draw_rectangle(0.0, 0.0, w, h, Color::from_rgba(20, 13, 17, 190));
                let pw = 620.0;
                let px = (w - pw) * 0.5;
                let py = h * 0.28;
                panel(px, py, pw, 330.0, Color::from_rgba(49, 29, 42, 250), Color::from_rgba(245, 194, 117, 255));
                // Decorative animated stars
                for i in 0..9 {
                    let a = now as f32 * 1.4 + i as f32 * 0.72;
                    let sx = w * 0.5 + a.cos() * (210.0 + (i % 3) as f32 * 25.0);
                    let sy = py + 72.0 + a.sin() * 100.0;
                    draw_circle(sx, sy, 2.0 + (i % 3) as f32, Color::from_rgba(255, 220, 133, 190));
                }
                centered_text(&font, "ПОЗДРАВЛЯЕМ!", w * 0.5, py + 78.0, 38.0, GOLD);
                centered_text(&font, "Ты прошла все 5 уровней!", w * 0.5, py + 128.0, 23.0, WHITE);
                centered_text(&font, "ЖДИТЕ ОБНОВЛЕНИЯ!", w * 0.5, py + 188.0, 31.0, Color::from_rgba(255, 214, 155, 255));
                centered_text(&font, "Новые комнаты появятся в следующей версии", w * 0.5, py + 225.0, 16.0, Color::from_rgba(237, 211, 199, 255));
                button(&font, "В МЕНЮ", w * 0.5 - 115.0, py + 252.0, 230.0, 52.0, (now * 2.0).sin() > 0.0);
                if let Some(point) = pointer_pressed() {
                    if Rect::new(w * 0.5 - 115.0, py + 252.0, 230.0, 52.0).contains(point) {
                        level_index = 0;
                        reset_level(&mut found, &mut found_at, &mut started_at, &mut paused_total, &mut hints, &mut hint_index, &mut hint_until);
                        transition_started = now;
                        screen = Screen::Menu;
                    }
                }
            }
        }

        // A soft transition veil keeps scene changes from feeling abrupt.
        let fade_age = (now - transition_started) as f32;
        if fade_age < 0.32 {
            let alpha = (1.0 - fade_age / 0.32).clamp(0.0, 1.0) * 0.28;
            draw_rectangle(0.0, 0.0, w, h, Color::new(1.0, 0.88, 0.68, alpha));
        }

        // Start button and state transitions are handled above; present the frame.
        if screen == Screen::Menu {
            if let Some(point) = pointer_pressed() {
                let panel_h = 300.0;
                let py = (h - panel_h) * 0.5;
                let bx = w * 0.5 - 145.0;
                let by = py + 190.0;
                if Rect::new(bx, by, 290.0, 58.0).contains(point) {
                    level_index = 0;
                    reset_level(&mut found, &mut found_at, &mut started_at, &mut paused_total, &mut hints, &mut hint_index, &mut hint_until);
                    transition_started = now;
                    screen = Screen::Playing;
                }
            }
        }

        next_frame().await;
    }
}

