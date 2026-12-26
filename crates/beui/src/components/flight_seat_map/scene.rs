//! The cabin in its stage, and the seats as something to press.

use super::{cabin::*, camera::Camera, seat::*, *};
use crate::vector::{Placement, SvgPath, drawing};
use gpui::Div;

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
        let settled = Camera::new(width, self.cabin.size, tilt);
        // The cabin settles from a steeper angle while its seats stand up.
        let steep = if seen.is_some() { tilt } else { tilt + STEEPER };
        let steep = follow("tilt", steep, CABIN_SETTLE, window, cx);
        let camera = Camera {
            tilt: if reduce { tilt } else { steep },
            ..settled
        };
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
        let mut stage = div()
            .relative()
            .flex_none()
            .w(px(camera.stage[0]))
            .h(px(camera.stage[1]))
            .child(view.probe())
            .child(self.ground(&camera, &theme))
            .child(self.hull(&camera, &theme))
            .child(self.letters(&camera, &theme));
        for (row, seats) in self.cabin.rows.iter().zip(&rows) {
            stage = stage.child(self.floor(&camera, row, seats, &mut art, cx));
        }
        for (row, seats) in self.cabin.rows.iter().zip(&rows) {
            // Backs that lean alike share a plane.
            for seats in seats.chunk_by(|a, b| a.angle == b.angle) {
                stage = stage.child(backs(&camera, seats, &mut art, cx));
            }
            stage = stage.children(self.rests_in_front(&camera, row, seats, &mut art, cx));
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

    /// The shadow on the ground far below.
    fn ground(&self, camera: &Camera, theme: &crate::Theme) -> Div {
        // Drawn at half its size, because it is blurred anyway and has to fit in the window.
        let [w, h] = self.cabin.size.map(|side| side / 2.);
        let (w, h) = (w - 24., h - 96.);
        let local = Transform::new()
            .translate_3d(24., 96., -70.)
            .scale_xy(2., 2.);
        let shape = div()
            .size_full()
            .rounded(px(w.min(h) / 2.))
            .bg(alpha(theme.foreground, 0.15));
        camera.place([0., 0., w, h], local, effect(shape).blur(5.))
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

    fn letters(&self, camera: &Camera, theme: &crate::Theme) -> Div {
        let height = LETTERS - 4.;
        let letters = self.cabin.columns.iter().map(|(x, letter)| {
            sign(letter.clone(), theme)
                .left(px(*x))
                .top_0()
                .w(px(SEAT_W))
                .h(px(height))
        });
        let letters = div().size_full().children(letters);
        let rect = [0., Cabin::top(), self.cabin.size[0], height];
        camera.place(rect, Transform::new(), letters)
    }

    /// What lies on the floor in a row, and the armrests just above it.
    fn floor(&self, camera: &Camera, row: &Row, seats: &[View], art: &mut Art, cx: &App) -> Div {
        let theme = cx.theme();
        let width = self.cabin.size[0];
        let mut floor = div().relative().size_full();
        if row.exit {
            for x in [11., width - 17.] {
                floor = floor.child(
                    div()
                        .absolute()
                        .left(px(x))
                        .top(px(row.pitch + 4.))
                        .w(px(6.))
                        .h(px(SEAT_D - 8.))
                        .rounded_full()
                        .bg(alpha(theme.success, 0.8))
                        .child(box_shadow(
                            px(3.),
                            [shadow(0., 0., 10., 0., alpha(theme.success, 0.6))],
                        )),
                );
            }
        }
        if let Some(x) = self.cabin.aisle {
            // Half a pixel down, where Chrome rounds the line to.
            let number = sign(row.number.to_string().into(), theme)
                .left(px(x))
                .top(px(row.pitch + 0.5))
                .w(px(AISLE_W))
                .h(px(SEAT_D));
            floor = floor.child(number);
        }
        for view in seats {
            floor = floor.children(art.cushion(view.seat.x, row.pitch, view.fabric, cx));
            if let Some(t) = view.ring {
                let scale = 0.7 + 1.2 * t;
                let (w, h) = (SEAT_W * scale, SEAT_D * scale);
                floor = floor.child(
                    div()
                        .absolute()
                        .left(px(view.seat.x + (SEAT_W - w) / 2.))
                        .top(px(row.pitch + (SEAT_D - h) / 2.))
                        .w(px(w))
                        .h(px(h))
                        .rounded(px(10. * scale))
                        .border(px(2. * scale))
                        .border_color(alpha(theme.primary, 0.9 * (1. - t))),
                );
            }
        }
        for view in seats {
            for [left, top, bottom] in armrests(camera, row, view) {
                floor = floor.child(art.armrest(left, top, bottom, true, cx));
            }
        }
        let rect = [0., row.y, width, row.pitch + SEAT_D];
        camera.place(rect, Transform::new(), floor)
    }

    /// While a seatback rises, the part of it that is still lower than the armrests is behind them.
    fn rests_in_front(
        &self,
        camera: &Camera,
        row: &Row,
        seats: &[View],
        art: &mut Art,
        cx: &App,
    ) -> Option<Div> {
        let mut front = Vec::new();
        for view in seats {
            let rise = -view.angle.to_radians();
            let from = SEAT_D - ARMREST / rise.tan().max(1e-3);
            if rise.tan() < 0. || from >= SEAT_D - 2. {
                continue;
            }
            let [_, from] = camera.below([view.seat.x, view.y + from.max(0.), ARMREST]);
            let from = from - row.y;
            for [left, top, bottom] in armrests(camera, row, view) {
                front.push(
                    div()
                        .absolute()
                        .left(px(left))
                        .top(px(from))
                        .w(px(6.))
                        .h(px(bottom - from))
                        .overflow_hidden()
                        .child(art.armrest(0., top - from, bottom - from, false, cx)),
                );
            }
        }
        if front.is_empty() {
            return None;
        }
        let front = div().relative().size_full().children(front);
        let rect = [0., row.y, self.cabin.size[0], row.pitch + SEAT_D];
        Some(camera.place(rect, Transform::new(), front))
    }

    fn focus(&self, seat: &SharedString, cx: &mut App) -> FocusHandle {
        self.state.update(cx, |state, cx| {
            let handle = || cx.focus_handle();
            let entry = state.seats.entry(seat.clone());
            entry.or_insert_with(handle).clone()
        })
    }
}

/// Where the camera sees a seat's armrests on the floor: the left edge, top and bottom, from the
/// start of the row.
fn armrests(camera: &Camera, row: &Row, view: &View) -> [[f32; 3]; 2] {
    [view.seat.x, view.seat.x + SEAT_W - 6.].map(|x| {
        let below = |y| camera.below([x, view.y + y, ARMREST]);
        let ([left, top], [_, bottom]) = (below(6.), below(SEAT_D - 1.));
        [left, top - row.y, bottom - row.y]
    })
}

/// Small print on the floor.
fn sign(content: SharedString, theme: &crate::Theme) -> Div {
    div()
        .absolute()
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
fn backs(camera: &Camera, seats: &[View], art: &mut Art, cx: &App) -> Div {
    let theme = *cx.theme();
    let (first, last) = (&seats[0], &seats[seats.len() - 1]);
    let left = first.seat.x + 1.;
    let bottom = first.bottom();
    let mut row = div().relative().size_full();
    for view in seats {
        let mine = view.taken == Taken::Mine;
        let mut back = div()
            .absolute()
            .left(px(view.seat.x + 1. - left))
            .top_0()
            .w(px(BACK_W))
            .h(px(BACK_H + PEEK));
        if view.taken == Taken::Sold {
            let stranger = art.stranger(&view.seat.id, cx);
            back = back.child(
                div()
                    .absolute()
                    .left(px((BACK_W - HEAD - 6.) / 2.))
                    .top_0()
                    .children(stranger),
            );
        }
        let reduce = motion::reduced_motion(cx);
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
                .size(px(HEAD))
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
            back = back.child(
                div()
                    .absolute()
                    .left(px((BACK_W - HEAD) / 2.))
                    .top(px(drop))
                    .child(effect(head).opacity(opacity)),
            );
        }
        let corners = gpui::Corners {
            top_left: px(14.),
            top_right: px(14.),
            bottom_right: px(4.),
            bottom_left: px(4.),
        };
        let mut around = Vec::new();
        if view.ringed {
            around.push(ring(2., theme.background));
            around.push(ring(4., theme.muted_foreground));
        }
        if view.glow > 0. {
            let color = alpha(theme.primary, 0.5 * view.glow);
            around.push(shadow(0., 0., 20. * view.glow, 0., color));
        }
        let premium = view.seat.kind == SeatType::Premium;
        let shell = div()
            .absolute()
            .bottom_0()
            .left_0()
            .w(px(BACK_W))
            .h(px(BACK_H))
            .child(box_shadow(corners, around))
            .children(art.shell(view.fabric, premium, mine, cx));
        row = row.child(back.child(shell));
    }
    let width = last.seat.x - first.seat.x + BACK_W;
    let height = BACK_H + PEEK;
    let rect = [left, bottom - height, width, height];
    // Rings and glows end at the floor, which hides what is below it.
    const AROUND: f32 = 40.;
    let above = div()
        .absolute()
        .top(px(-AROUND))
        .left(px(-AROUND))
        .w(px(width + 2. * AROUND))
        .h(px(height + AROUND))
        .overflow_hidden()
        .child(
            div()
                .absolute()
                .top(px(AROUND))
                .left(px(AROUND))
                .w(px(width))
                .h(px(height))
                .child(row),
        );
    camera.place(rect, Camera::standing(bottom, first.angle), above)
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
        let theme = *cx.theme();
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
        let name = labels.seat.replace("{seat}", &seat.id);
        let about = format!(
            "{} · {}",
            labels.position(seat.position),
            labels.kind(seat.kind)
        );
        let tip = div()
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
                            .text_color(theme.muted_foreground)
                            .child(text(note).nowrap().tabular()),
                    ),
            )
            .child(
                div()
                    .font_weight(gpui::FontWeight::NORMAL)
                    .text_color(theme.muted_foreground)
                    .child(text(about).nowrap()),
            );
        div().absolute().left(middle - half).top(all.top()).child(
            Tooltip::new(SharedString::from(format!("{}-tip", seat.id)))
                .content(tip)
                .side_offset(px(14.) - (floor.top() - all.top()))
                .arrow()
                .rounded_xl()
                .px_3()
                .py_2()
                .child(button),
        )
    }
}
