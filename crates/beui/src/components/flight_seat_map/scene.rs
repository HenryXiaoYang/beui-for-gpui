//! The cabin in its stage, and the seats as something to press.

use super::{cabin::*, camera::Camera, plane::*, seat::*, *};
use crate::vector::{Placement, SvgPath, drawing};
use gpui::{Div, Size};

/// The cabin settling into its tilt on entry: a heavy, unhurried, critically damped glide, slower
/// than any UI spring because it moves the whole scene.
const CABIN_SETTLE: Transition = Transition::spring(90., 19., 1.);
/// How much steeper it starts.
const STEEPER: f32 = 20.;
/// Your own seat reclines a little.
const UPRIGHT: f32 = -90.;
const RECLINED: f32 = -102.;
/// Armrests are raised off the floor.
const ARMREST: f32 = 10.;

/// A seat as it is drawn this frame.
struct View<'a> {
    seat: &'a Seat,
    taken: Taken,
    /// Where its floor starts from the top of the cabin.
    y: f32,
    fabric: Shade,
    /// How far its back leans, from 0 for flat on the floor.
    angle: f32,
    /// Who sits there, and how far their head is up.
    heads: Vec<(SharedString, f32)>,
    /// The ring that spreads when a passenger lands, from 0 to 1.
    ring: Option<f32>,
    glow: f32,
    ringed: bool,
}

impl View<'_> {
    fn bottom(&self) -> f32 {
        self.y + SEAT_D
    }
}

impl Map {
    pub(super) fn scene(
        self: &Rc<Self>,
        width: f32,
        tilt: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let reduce = motion::reduced_motion(cx);
        let now = motion::now(cx);
        let view = in_view("in-view", 0.25, window, cx);
        let seen = view.seen(cx);
        let seen = self.state.update(cx, |state, _| {
            if seen || reduce {
                state.seen.get_or_insert(now);
            }
            state.seen
        });
        // The cabin settles from a steeper angle while its seats stand up.
        let steep = if seen.is_some() { tilt } else { tilt + STEEPER };
        let steep = follow("tilt", steep, CABIN_SETTLE, window, cx);
        let now_tilted = if reduce { tilt } else { steep };
        let camera = Camera::new(width, self.cabin.size, tilt, now_tilted);
        let span = self.cabin.rows.len() as f64 * 0.045 + 0.7;
        let intro = !reduce && seen.is_some_and(|since| now - since < span);
        let rows: Vec<Vec<View>> = self
            .cabin
            .rows
            .iter()
            .map(|row| {
                let seat = |seat| self.view(row, seat, seen.is_some(), intro, window, cx);
                row.seats.iter().map(seat).collect()
            })
            .collect();

        let theme = *cx.theme();
        let mut art = self
            .state
            .update(cx, |state, _| std::mem::take(&mut state.art));
        let room = self.state.read(cx).room;
        let room = room.unwrap_or(window.viewport_size());
        let room = room.map(|side| f32::from(side) - 2. * REACH);
        // Between the columns.
        let seams = self.cabin.columns.iter().map(|(x, _)| x - GAP / 2.);
        let seams: Vec<f32> = seams.collect();
        let mut stage = div()
            .relative()
            .flex_none()
            .w(px(camera.stage[0]))
            .h(px(camera.stage[1]))
            .child(view.probe())
            .child(self.measure_room());
        let place = |stage, plane: Plane| plane.place(&camera, room.width, &seams, stage);
        stage = place(stage, self.ground(room, &theme));
        stage = stage.child(self.hull(&camera, &theme));
        stage = place(stage, self.letters(&theme));
        // Rows share one plane as far as there is room for it.
        let mut floor: Option<Plane> = None;
        for (row, seats) in self.cabin.rows.iter().zip(&rows) {
            let items = self.floor(&camera, row, seats, &mut art, cx);
            let end = row.y + row.pitch + SEAT_D;
            match &mut floor {
                Some(floor) if end - floor.rect[1] <= room.height => {
                    floor.rect[3] = end - floor.rect[1];
                    floor.items.extend(items);
                }
                _ => {
                    let rect = [0., row.y, self.cabin.size[0], end - row.y];
                    if let Some(full) = floor.replace(Plane::floor(rect, items)) {
                        stage = place(stage, full);
                    }
                }
            }
        }
        if let Some(floor) = floor {
            stage = place(stage, floor);
        }
        for (row, seats) in self.cabin.rows.iter().zip(&rows) {
            // Backs that lean alike share a plane.
            for seats in seats.chunk_by(|a, b| a.angle == b.angle) {
                stage = place(stage, backs(seats, &mut art, cx));
            }
            let front = self.rests_in_front(&camera, seats, &mut art, cx);
            if !front.is_empty() {
                let rect = [0., row.y, self.cabin.size[0], row.pitch + SEAT_D];
                stage = place(stage, Plane::floor(rect, front));
            }
        }
        self.state.update(cx, |state, _| state.art = art);
        stage.child(self.buttons(&camera, &rows, cx))
    }

    fn view<'a>(
        &self,
        row: &Row,
        seat: &'a Seat,
        risen: bool,
        intro: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> View<'a> {
        let taken = self.status(seat);
        let reduce = motion::reduced_motion(cx);
        let focus = self.focus(&seat.id, cx);
        window.with_id(seat.id.clone(), |window| {
            // Seats lie flat until the cabin comes into view, then stand row by row.
            let angle = match (risen, taken) {
                (false, _) => 0.,
                (true, Taken::Mine) => RECLINED,
                (true, _) => UPRIGHT,
            };
            let lean = if intro {
                // An aisle counts as a seat here.
                let column = self.cabin.columns.iter().position(|(x, _)| *x == seat.x);
                let across = column.unwrap_or_default() as f32 * 0.015;
                SPRING_PANEL.delay(across + seat.row as f32 * 0.045)
            } else if reduce {
                Transition::NONE
            } else {
                SPRING_SWAP
            };
            let angle = animated("angle", angle, lean, window, cx);

            let holder = self.occupant(&seat.id).map(|holder| initials(&holder.name));
            let (enter, exit) = if reduce {
                let fade = Transition::tween(0.15, Ease::CSS_OUT);
                (fade, fade)
            } else {
                (SPRING_SWAP, Transition::tween(0.16, Ease::OUT))
            };
            let heads = presence_list("heads", holder.as_slice(), enter, exit, window, cx);
            let heads = heads.into_iter().map(|head| {
                let up = if head.initial && head.presence.open {
                    1.
                } else {
                    head.presence.progress
                };
                (head.key, up)
            });
            let heads = heads.collect();

            const RING: f32 = 0.7;
            let mine = (taken == Taken::Mine).then(|| holder.clone()).flatten();
            let ring = mine.filter(|_| !reduce).and_then(|holder| {
                let seconds = motion::elapsed("ring", holder, Some(RING), window, cx);
                (seconds < RING).then(|| Ease::OUT.at(seconds / RING))
            });
            let glow = if taken == Taken::Mine { 1. } else { 0. };
            let fade = Transition::css(0.2, Ease::TAILWIND);
            let glow = animated("glow", glow, fade, window, cx);
            View {
                seat,
                taken,
                y: row.y + row.pitch,
                fabric: fabric(seat.kind, taken, cx.theme()),
                angle,
                heads,
                ring,
                glow,
                ringed: focus_visible("ringed", &focus, window, cx),
            }
        })
    }

    /// Finds out how much shows at once of what the map is in.
    fn measure_room(&self) -> impl IntoElement + use<> {
        let state = self.state.clone();
        gpui::canvas(
            move |_, window, cx| {
                let room = Some(window.content_mask().bounds.size);
                state.update(cx, |state, _| {
                    if state.room != room {
                        state.room = room;
                        window.request_animation_frame();
                    }
                });
            },
            |_, _, _, _| {},
        )
        .absolute()
    }

    /// The shadow on the ground far below.
    fn ground(&self, room: Size<f32>, theme: &crate::Theme) -> Plane {
        let [w, h] = self.cabin.size;
        let (w, h) = ((w - 48.).max(0.), (h - 192.).max(0.));
        // Drawn at half its size or less, because it is blurred anyway and has to fit in the room.
        let by = (w / room.width.max(32.))
            .max(h / room.height.max(32.))
            .ceil()
            .max(2.);
        let (w, h) = (w / by, h / by);
        let shape = div()
            .size_full()
            .rounded(px(w.min(h) / 2.))
            .bg(alpha(theme.foreground, 0.15));
        let rect = [0., 0., w, h];
        Plane {
            rect,
            local: Transform::new()
                .translate_3d(24., 96., -70.)
                .scale_xy(by, by),
            blur: 10. / by,
            items: vec![Item::Element(rect, shape.into_any_element())],
        }
    }

    /// The cabin floor, rounded at both ends, with a carpet down the aisle.
    fn hull(&self, camera: &Camera, theme: &crate::Theme) -> Div {
        let camera = *camera;
        let [w, h] = self.cabin.size;
        let aisle = self.cabin.aisle;
        let edge = alpha(theme.foreground, 0.2);
        let hull = mix(theme.background, theme.foreground, 0.05);
        let carpet = mix(theme.background, theme.foreground, 0.09);
        // Points along the outline, close enough together to look round. The other way round it
        // cuts a hole.
        let outline = move |inset: f32, back: bool| {
            const STEPS: usize = 24;
            let end = END.min(h / 2.);
            let (rx, ry) = (w / 2. - inset, end - inset);
            let corner = |corner: usize, step: usize| {
                let turn = (corner as f32 + step as f32 / STEPS as f32) * 90.;
                let (sin, cos) = turn.to_radians().sin_cos();
                let y = if corner < 2 { h - end } else { end };
                camera.project([w / 2. + rx * cos, y + ry * sin, 0.])
            };
            let mut points: Vec<_> = (0..4)
                .flat_map(|side| (0..=STEPS).map(move |step| (side, step)))
                .map(|(side, step)| corner(side, step))
                .collect();
            if back {
                points.reverse();
            }
            points
        };
        let trace = |loops: Vec<Vec<[f32; 2]>>| {
            let mut path = SvgPath::builder();
            for points in loops {
                for (i, [x, y]) in points.into_iter().enumerate() {
                    path = if i == 0 {
                        path.move_to(x, y)
                    } else {
                        path.line_to(x, y)
                    };
                }
                path = path.close();
            }
            path.build()
        };
        let floor = trace(vec![outline(0., false)]);
        let border = trace(vec![outline(0., false), outline(1., true)]);
        let carpet = aisle.map(|x| {
            let (top, bottom) = (Cabin::top(), h - Cabin::top());
            let corners = Camera::corners([x, top, AISLE_W, bottom - top]);
            let corners = corners.map(|corner| camera.project(corner));
            (trace(vec![corners.to_vec()]), carpet)
        });
        div().cover().child(
            drawing(move |bounds, window, _| {
                let at = Placement::at(bounds.origin, 1.);
                floor.fill(at, hull, window);
                border.fill(at, edge, window);
                if let Some((path, color)) = carpet {
                    path.fill(at, color, window);
                }
            })
            .cover(),
        )
    }

    fn letters(&self, theme: &crate::Theme) -> Plane {
        let (top, height) = (Cabin::top(), LETTERS - 4.);
        let letters = self.cabin.columns.iter().map(|(x, letter)| {
            let letter = sign(letter.clone(), theme).into_any_element();
            Item::Element([*x, top, SEAT_W, height], letter)
        });
        let rect = [0., top, self.cabin.size[0], height];
        Plane::floor(rect, letters.collect())
    }

    /// What lies on the floor in a row, and the armrests just above it.
    fn floor(
        &self,
        camera: &Camera,
        row: &Row,
        seats: &[View],
        art: &mut Art,
        cx: &App,
    ) -> Vec<Item> {
        let theme = cx.theme();
        let top = row.y + row.pitch;
        let mut items = Vec::new();
        if row.exit {
            let glow = [shadow(0., 0., 10., 0., alpha(theme.success, 0.6))];
            for x in [11., self.cabin.size[0] - 17.] {
                let mark = div()
                    .size_full()
                    .rounded_full()
                    .bg(alpha(theme.success, 0.8))
                    .child(box_shadow(px(3.), glow));
                let rect = [x, top + 4., 6., SEAT_D - 8.];
                items.push(Item::Element(rect, mark.into_any_element()));
            }
        }
        if let Some(x) = self.cabin.aisle {
            let number = sign(row.number.to_string().into(), theme);
            // Half a pixel down, where Chrome rounds the line to.
            let rect = [x, top + 0.5, AISLE_W, SEAT_D];
            items.push(Item::Element(rect, number.into_any_element()));
        }
        for view in seats {
            let cushion = art.cushion(view.seat.x, top, view.fabric, cx);
            items.extend(cushion.into_iter().flatten());
            if let Some(t) = view.ring {
                let scale = 0.7 + 1.2 * t;
                let (w, h) = (SEAT_W * scale, SEAT_D * scale);
                let ring = div()
                    .size_full()
                    .rounded(px(10. * scale))
                    .border(px(2. * scale))
                    .border_color(alpha(theme.primary, 0.9 * (1. - t)));
                let (x, y) = (view.seat.x + (SEAT_W - w) / 2., top + (SEAT_D - h) / 2.);
                items.push(Item::Element([x, y, w, h], ring.into_any_element()));
            }
        }
        for view in seats {
            for [left, top, bottom] in armrests(camera, view) {
                let rest = art.armrest(left, top, bottom, cx);
                items.extend(rest.into_iter().flatten());
            }
        }
        items
    }

    /// While a seatback rises, the part of it that is still lower than the armrests is behind them.
    fn rests_in_front(
        &self,
        camera: &Camera,
        seats: &[View],
        art: &mut Art,
        cx: &App,
    ) -> Vec<Item> {
        let mut front = Vec::new();
        for view in seats {
            let rise = -view.angle.to_radians();
            let from = SEAT_D - ARMREST / rise.tan().max(1e-3);
            if rise.tan() < 0. || from >= SEAT_D - 2. {
                continue;
            }
            let [_, from] = camera.below([view.seat.x, view.y + from.max(0.), ARMREST]);
            for [left, top, bottom] in armrests(camera, view) {
                let [_, rest] = art.armrest(left, top, bottom, cx);
                if let Some(Item::Picture([x, _, w, _], whole, image)) = rest {
                    front.push(Item::Picture([x, from, w, bottom - from], whole, image));
                }
            }
        }
        front
    }

    fn focus(&self, seat: &SharedString, cx: &mut App) -> FocusHandle {
        self.state.update(cx, |state, cx| {
            let handle = || cx.focus_handle();
            let entry = state.seats.entry(seat.clone());
            entry.or_insert_with(handle).clone()
        })
    }
}

/// Where the camera sees a seat's armrests on the floor: the left edge, top and bottom.
fn armrests(camera: &Camera, view: &View) -> [[f32; 3]; 2] {
    [view.seat.x, view.seat.x + SEAT_W - 6.].map(|x| {
        let below = |y| camera.below([x, view.y + y, ARMREST]);
        let ([left, top], [_, bottom]) = (below(6.), below(SEAT_D - 1.));
        [left, top, bottom]
    })
}

/// Small print on the floor.
fn sign(content: SharedString, theme: &crate::Theme) -> Div {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .type_px(11., 11. / 0.7)
        .semibold()
        .text_color(theme.muted_foreground)
        .child(text(content).tabular())
}

/// Seatbacks that stand side by side at the rear edge of their cushions, with the heads behind
/// them.
fn backs(seats: &[View], art: &mut Art, cx: &App) -> Plane {
    let theme = *cx.theme();
    let reduce = motion::reduced_motion(cx);
    let (first, last) = (&seats[0], &seats[seats.len() - 1]);
    let bottom = first.bottom();
    let top = bottom - BACK_H - PEEK;
    let mut items = Vec::new();
    let mut glows = false;
    for view in seats {
        let left = view.seat.x + 1.;
        let mine = view.taken == Taken::Mine;
        if view.taken == Taken::Sold {
            let at = [left + (BACK_W - HEAD - 6.) / 2., top];
            items.extend(art.stranger(at, &view.seat.id, cx));
        }
        for (holder, up) in &view.heads {
            let (color, ink) = if mine {
                (theme.background, theme.primary)
            } else {
                (theme.primary, theme.primary_foreground)
            };
            let (drop, opacity) = if reduce {
                (0., *up)
            } else {
                ((HEAD + 4.) * (1. - up), 1.)
            };
            let head = div()
                .relative()
                .size_full()
                .rounded_full()
                .bg(color)
                .when(mine, |this| {
                    this.child(box_shadow(px(HEAD / 2.), [ring(2., theme.primary)]))
                })
                .flex()
                .items_center()
                .justify_center()
                .type_px(9., 9.)
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(ink)
                .child(text(holder.clone()));
            let rect = [left + (BACK_W - HEAD) / 2., top + drop, HEAD, HEAD];
            let head = effect(head).opacity(opacity).into_any_element();
            items.push(Item::Element(rect, head));
        }
        let mut around = Vec::new();
        if view.ringed {
            around.push(ring(2., theme.background));
            around.push(ring(4., theme.muted_foreground));
        }
        if view.glow > 0. {
            let color = alpha(theme.primary, 0.5 * view.glow);
            around.push(shadow(0., 0., 20. * view.glow, 0., color));
        }
        if !around.is_empty() {
            glows = true;
            let corners = gpui::Corners {
                top_left: px(14.),
                top_right: px(14.),
                bottom_right: px(4.),
                bottom_left: px(4.),
            };
            // Rings and glows end at the floor, which hides what is below it.
            let shell = div()
                .absolute()
                .bottom_0()
                .left(px(AROUND))
                .w(px(BACK_W))
                .h(px(BACK_H))
                .child(box_shadow(corners, around));
            let above = div().relative().size_full().overflow_hidden().child(shell);
            let (w, h) = (BACK_W + 2. * AROUND, BACK_H + AROUND);
            let rect = [left - AROUND, bottom - h, w, h];
            items.push(Item::Element(rect, above.into_any_element()));
        }
        let premium = view.seat.kind == SeatType::Premium;
        let at = [left, bottom - BACK_H];
        items.extend(art.shell(at, view.fabric, premium, mine, cx));
    }
    /// How far rings and glows reach.
    const AROUND: f32 = 40.;
    let around = if glows { AROUND } else { 0. };
    let left = first.seat.x + 1. - around;
    let right = last.seat.x + 1. + BACK_W + around;
    Plane {
        rect: [left, top - around, right - left, bottom - top + around],
        local: Camera::standing(bottom, first.angle),
        blur: 0.,
        items,
    }
}

impl Map {
    /// The seats for the pointer, the keyboard and assistive technology. What is drawn in 3D takes
    /// no events, so these lie over it.
    fn buttons(
        self: &Rc<Self>,
        camera: &Camera,
        rows: &[Vec<View>],
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let mut grid = div()
            .id("grid")
            .role(Role::Grid)
            .aria_label(self.labels.map.clone())
            .cover();
        for (row, seats) in self.cabin.rows.iter().zip(rows) {
            let buttons: Vec<_> = seats
                .iter()
                .map(|view| self.button(camera, view, cx))
                .collect();
            grid = grid.child(
                div()
                    .id(("row", u64::from(row.number)))
                    .role(Role::Row)
                    .cover()
                    .children(buttons),
            );
        }
        let map = self.clone();
        grid.on_key_down(move |event, window, cx| map.key(event, window, cx))
    }

    fn button(
        self: &Rc<Self>,
        camera: &Camera,
        view: &View,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let seat = view.seat;
        let place = [seat.x, view.y, SEAT_W, SEAT_D];
        let floor = camera.cover(Camera::corners(place));
        let tops = Camera::tops(
            [seat.x + 1., view.bottom(), BACK_W],
            BACK_H + PEEK,
            view.angle,
        );
        let all = camera.cover(Camera::corners(place).into_iter().chain(tops));
        // The label goes over the middle of the seat's place on the floor.
        let middle = floor.center().x;
        let half = (middle - all.left()).max(all.right() - middle);

        let focus = self.focus(&seat.id, cx);
        let (map, id) = (self.clone(), seat.id.clone());
        let button = div()
            .id(seat.id.clone())
            .role(Role::Button)
            .aria_label(self.seat_name(seat))
            .when(view.taken == Taken::Sold, |this| {
                this.aria(|node| node.set_disabled())
            })
            .aria_selected(matches!(view.taken, Taken::Mine | Taken::Other))
            // Nearer seats cover those behind them.
            .block_mouse_except_scroll()
            .w(half * 2.)
            .h(all.size.height)
            .cursor(if view.taken == Taken::Sold {
                CursorStyle::OperationNotAllowed
            } else {
                CursorStyle::PointingHand
            })
            .track_focus(&focus.tab_stop(self.tab_stop.as_ref() == Some(&seat.id)))
            .on_click(move |_, window, cx| map.pick(&id, window, cx));
        let note = match view.taken {
            Taken::Sold => self.labels.taken.clone(),
            Taken::Free => self.money(seat.price),
            _ => self
                .occupant(&seat.id)
                .map_or_else(SharedString::default, |holder| holder.name.clone()),
        };
        let labels = &self.labels;
        let tip = Tip {
            seat: labels.seat.clone(),
            id: seat.id.clone(),
            note,
            position: labels.position(seat.position).clone(),
            kind: labels.kind(seat.kind).clone(),
        };
        div().absolute().left(middle - half).top(all.top()).child(
            Tooltip::new(SharedString::from(format!("{}-tip", seat.id)))
                .content(tip)
                .side_offset(px(14.) - (floor.top() - all.top()))
                .arrow(true)
                .rounded_xl()
                .px_3()
                .py_2()
                .child(button),
        )
    }
}

/// What a seat's tooltip says. Only put together when it shows.
#[derive(IntoElement)]
struct Tip {
    seat: SharedString,
    id: SharedString,
    note: SharedString,
    position: SharedString,
    kind: SharedString,
}

impl RenderOnce for Tip {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let name = self.seat.replace("{seat}", &self.id);
        let about = format!("{} · {}", self.position, self.kind);
        div()
            .flex()
            .flex_col()
            .gap_0p5()
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .justify_between()
                    .gap_4()
                    .child(div().semibold().child(text(name).nowrap()))
                    .child(
                        div()
                            .text_color(muted)
                            .child(text(self.note).nowrap().tabular()),
                    ),
            )
            .child(
                div()
                    .font_weight(gpui::FontWeight::NORMAL)
                    .text_color(muted)
                    .child(text(about).nowrap()),
            )
    }
}
