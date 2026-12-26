use beui::{
    avatar_group::{AvatarGroup, AvatarGroupMember, AvatarSize},
    prelude::*,
};

const MEMBERS: [(&str, &str, Option<&str>); 8] = [
    ("maya", "Maya Chen", Some("1494790108377-be9c29b29330")),
    ("leo", "Leo Hart", Some("1507003211169-0a1dd7228f2d")),
    ("ines", "Ines Duarte", Some("1438761681033-6461ffad8d80")),
    ("sam", "Sam Okafor", Some("1500648767791-00dcc994a43e")),
    ("noah", "Noah Berg", Some("1472099645785-5658abf4ff4e")),
    ("aria", "Aria Patel", None),
    ("zoe", "Zoe Laurent", Some("1534528741775-53994a69daeb")),
    ("kai", "Kai Moreno", None),
];

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    let members = MEMBERS.map(|(id, name, photo)| {
        let member = AvatarGroupMember::new(id, name);
        match photo {
            Some(photo) => member.src(format!(
                "https://images.unsplash.com/photo-{photo}?auto=format&fit=crop&w=96&h=96&q=80"
            )),
            None => member,
        }
    });
    AvatarGroup::new("members", members)
        .max(4)
        .size(AvatarSize::Lg)
        .aria_label("Project members")
        .into_any_element()
}
