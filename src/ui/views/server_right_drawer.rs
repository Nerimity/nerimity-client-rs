use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use nsh_core::element::{IntoElement, ParentElement, component};
use nsh_core::prelude::*;

use crate::stores::channels::Channel;
use crate::stores::server_members::ServerMember;
use crate::stores::server_roles::ServerRole;
use crate::stores::servers::Server;
use crate::stores::store::Store;
use crate::stores::user_presences::UserPresence;
use crate::stores::users::User;
use crate::theme;
use crate::ui::components::avatar::avatar;
use crate::ui::components::basic_item::basic_item;
use crate::ui::components::drawer::{DrawerContext, DrawerVisibleSide};
use crate::ui::components::gradient_text::gradient_text;
use crate::ui::hooks::current_server::CurrentServerHook;

#[derive(Clone, PartialEq)]
struct PreparedRole {
    name: String,
    key: String,
}

#[derive(Clone, PartialEq)]
struct PreparedMember {
    user_id: String,
    key: String,
    display_name: String,
    sort_key: String,
    avatar: Option<String>,
    hex_color: String,
    top_color: Option<String>,
    role_rank: Option<usize>,
    role_ids: Vec<String>,
}

#[derive(Clone, PartialEq)]
struct PreparedServer {
    server_id: String,
    created_by_id: String,
    default_role_id: String,
    default_is_admin: bool,
    admin_role_ids: HashSet<String>,
    ordered_roles: Vec<PreparedRole>,
    offline_key: String,
    members: Vec<Rc<PreparedMember>>,
}

#[derive(Clone, PartialEq)]
enum DrawerRow {
    RoleHeader {
        key: String,
        name: String,
        count: usize,
    },
    Member(Rc<PreparedMember>),
}

impl DrawerRow {
    fn key(&self) -> String {
        match self {
            Self::RoleHeader { key, .. } => key.clone(),
            Self::Member(member) => member.key.clone(),
        }
    }
}

// TODO: move this to a seperate file. just for testing.
const PUBLIC_CHANNEL: i32 = 1 << 0;
const ROLE_ADMIN: i32 = 1 << 0;

fn has_bit(value: i32, bit: i32) -> bool {
    value & bit != 0
}

fn prepare_server(
    server: &Server,
    sorted_roles: &[ServerRole],
    members: &HashMap<String, ServerMember>,
    users: &HashMap<String, User>,
) -> PreparedServer {
    let mut ordered_roles = Vec::with_capacity(sorted_roles.len());
    let mut admin_role_ids = HashSet::new();
    let mut default_is_admin = false;
    let mut default_role_rank: Option<usize> = None;

    let mut role_lookup: HashMap<&str, (Option<usize>, usize, Option<&str>)> =
        HashMap::with_capacity(sorted_roles.len());

    for (color_order, role) in sorted_roles.iter().enumerate() {
        let is_admin = has_bit(role.permissions, ROLE_ADMIN);
        if is_admin {
            admin_role_ids.insert(role.id.clone());
        }
        if role.id == server.default_role_id {
            default_is_admin = is_admin;
        }

        let visible_rank = if !role.hide_role {
            let rank = ordered_roles.len();
            if role.id == server.default_role_id {
                default_role_rank = Some(rank);
            }
            ordered_roles.push(PreparedRole {
                name: role.name.clone(),
                key: format!("role:{}:{}", server.id, role.id),
            });
            Some(rank)
        } else {
            None
        };

        role_lookup.insert(
            role.id.as_str(),
            (visible_rank, color_order, role.hex_color.as_deref()),
        );
    }

    let mut prepared_members: Vec<Rc<PreparedMember>> = Vec::with_capacity(members.len());
    for member in members.values() {
        let mut best_visible_rank: Option<usize> = None;
        let mut best_color_order = usize::MAX;
        let mut top_color: Option<&str> = None;

        for role_id in &member.role_ids {
            if let Some(&(visible_rank, color_order, hex_color)) = role_lookup.get(role_id.as_str())
            {
                if let Some(rank) = visible_rank {
                    if best_visible_rank.map_or(true, |best| rank < best) {
                        best_visible_rank = Some(rank);
                    }
                }
                if hex_color.is_some() && color_order < best_color_order {
                    best_color_order = color_order;
                    top_color = hex_color;
                }
            }
        }

        let user = users.get(&member.user_id);
        let display_name = member
            .nickname
            .as_deref()
            .or_else(|| user.map(|u| u.username.as_str()))
            .unwrap_or("")
            .to_owned();
        let sort_key = if display_name
            .bytes()
            .any(|b| b.is_ascii_uppercase() || b >= 0x80)
        {
            display_name.to_lowercase()
        } else {
            display_name.clone()
        };

        prepared_members.push(Rc::new(PreparedMember {
            user_id: member.user_id.clone(),
            key: format!("member:{}:{}", server.id, member.user_id),
            display_name,
            sort_key,
            avatar: user.and_then(|u| u.avatar.clone()),
            hex_color: user.map(|u| u.hex_color.clone()).unwrap_or_default(),
            top_color: top_color.map(str::to_owned),
            role_rank: best_visible_rank.or(default_role_rank),
            role_ids: member.role_ids.clone(),
        }));
    }

    prepared_members.sort_by(|a, b| a.sort_key.cmp(&b.sort_key));

    PreparedServer {
        server_id: server.id.clone(),
        created_by_id: server.created_by_id.clone(),
        default_role_id: server.default_role_id.clone(),
        default_is_admin,
        admin_role_ids,
        ordered_roles,
        offline_key: format!("role:{}:offline", server.id),
        members: prepared_members,
    }
}

fn build_rows(
    prepared: &PreparedServer,
    channel: &Channel,
    presences: &HashMap<String, UserPresence>,
) -> Vec<DrawerRow> {
    let channel_permissions = channel.permissions.as_deref().unwrap_or(&[]);
    let mut default_is_public = prepared.default_is_admin;
    let mut visible_role_ids: HashSet<&str> = HashSet::with_capacity(channel_permissions.len());

    for permission in channel_permissions {
        if has_bit(permission.permissions, PUBLIC_CHANNEL) {
            if permission.role_id == prepared.default_role_id {
                default_is_public = true;
            }
            visible_role_ids.insert(permission.role_id.as_str());
        }
    }

    let mut groups: Vec<Vec<usize>> = (0..prepared.ordered_roles.len())
        .map(|_| Vec::new())
        .collect();
    let mut offline: Vec<usize> = Vec::new();

    for (idx, member) in prepared.members.iter().enumerate() {
        let can_view = default_is_public
            || member.user_id == prepared.created_by_id
            || member.role_ids.iter().any(|role_id| {
                prepared.admin_role_ids.contains(role_id)
                    || visible_role_ids.contains(role_id.as_str())
            });
        if !can_view {
            continue;
        }

        let is_offline = presences
            .get(&member.user_id)
            .map_or(true, |presence| presence.status == 0);

        if is_offline {
            offline.push(idx);
        } else if let Some(rank) = member.role_rank {
            groups[rank].push(idx);
        }
    }

    let mut rows = Vec::with_capacity(prepared.members.len() + prepared.ordered_roles.len() + 1);

    for (rank, group) in groups.into_iter().enumerate() {
        if !group.is_empty() {
            let role = &prepared.ordered_roles[rank];
            rows.push(DrawerRow::RoleHeader {
                key: role.key.clone(),
                name: role.name.clone(),
                count: group.len(),
            });
            rows.extend(
                group
                    .into_iter()
                    .map(|idx| DrawerRow::Member(Rc::clone(&prepared.members[idx]))),
            );
        }
    }

    if !offline.is_empty() {
        rows.push(DrawerRow::RoleHeader {
            key: prepared.offline_key.clone(),
            name: "Offline".to_owned(),
            count: offline.len(),
        });
        rows.extend(
            offline
                .into_iter()
                .map(|idx| DrawerRow::Member(Rc::clone(&prepared.members[idx]))),
        );
    }

    rows
}

fn render_drawer_row(row: DrawerRow) -> AnyElement {
    match row {
        DrawerRow::RoleHeader { name, count, .. } => view()
            .w_full()
            .items_start()
            .mx_2()
            .my_2()
            .child(
                view()
                    .self_start()
                    .max_w(relative(1.0))
                    .items_start()
                    .px_1p5()
                    .py_1()
                    .child(
                        text(format!("{name} ~ {count}"))
                            .max_w(relative(1.0))
                            .whitespace_normal()
                            .opacity(0.6)
                            .font_weight(FontWeight::BOLD)
                            .text_xs(),
                    )
                    .rounded_full()
                    .bg(theme::ITEM_HOVERED_COLOR),
            )
            .into_element(),
        DrawerRow::Member(member) => member_item(member).into_element(),
    }
}

#[component]
pub fn ServerRightDrawer() -> impl IntoElement {
    let store = use_context::<Store>().expect("Store context missing");
    let current_server =
        use_context::<CurrentServerHook>().expect("Current server hook context missing");
    let servers_store = store.servers;
    let channels_store = store.channels;
    let members_store = store.server_members;
    let presences_store = store.user_presences;
    let users_store = store.users;

    let selected_server_id = servers_store.selected_id();

    let selected_channel_id = channels_store.selected_id();
    let drawer = use_context::<DrawerContext>().expect("Drawer context missing");

    let opened_channel_id = signal(None);

    let render_members = computed(move || {
        let channel_id = selected_channel_id.get();

        if channel_id.is_some() && opened_channel_id.get() == channel_id {
            return true;
        }

        match drawer.visible_side.get() {
            DrawerVisibleSide::Both => true,
            DrawerVisibleSide::Right => {
                opened_channel_id.set(channel_id);
                true
            }
            _ => false,
        }
    });

    let prepared = computed(move || {
        let Some(server_id) = selected_server_id.get() else {
            return None;
        };
        if !render_members.get() {
            return None;
        }

        let server = servers_store
            .by_id()
            .with(|servers| servers.get(&server_id).cloned());
        let Some(server) = server else {
            return None;
        };

        let result = current_server.sorted_roles().with(|sorted_roles| {
            members_store.by_server_id().with(|all_members| {
                let empty_members = HashMap::new();
                let members = all_members.get(&server_id).unwrap_or(&empty_members);
                users_store
                    .by_id()
                    .with(|users| Rc::new(prepare_server(&server, sorted_roles, members, users)))
            })
        });

        Some(result)
    });

    let rows = computed(move || {
        let Some(channel_id) = selected_channel_id.get() else {
            return Vec::new();
        };

        if !render_members.get() {
            return Vec::new();
        }

        let Some(channel) = channels_store
            .by_id()
            .with(|channels| channels.get(&channel_id).cloned())
        else {
            return Vec::new();
        };

        prepared.with(|prepared| {
            let Some(prepared) = prepared.as_ref() else {
                return Vec::new();
            };
            if channel.server_id.as_deref() != Some(prepared.server_id.as_str()) {
                return Vec::new();
            }

            presences_store
                .by_id()
                .with(|presences| build_rows(prepared, &channel, presences))
        })
    });

    list(
        move || rows.with(|items| items.len()),
        move |at| {
            dynamic(move || {
                rows.with(|items| {
                    items
                        .get(at.index())
                        .cloned()
                        .map(render_drawer_row)
                        .unwrap_or_else(|| text("").into_element())
                })
            })
        },
    )
    .keys(move || rows.with(|items| items.iter().map(DrawerRow::key).collect::<Vec<_>>()))
    .bg(theme::DRAWER_BG)
    .w_full()
    .flex_1()
}

fn member_item(member: Rc<PreparedMember>) -> impl IntoElement {
    let avatar_member = Rc::clone(&member);
    let hex_member = Rc::clone(&member);
    let color_member = Rc::clone(&member);
    let text_member = member;

    basic_item()
        .px_1()
        .mx_2()
        .py_1()
        .flex_1()
        .gap_2()
        .items_center()
        .rounded_full()
        .flex_row()
        .child(
            avatar()
                .avatar(move || avatar_member.avatar.clone())
                .hex_color(move || hex_member.hex_color.clone())
                .size_8()
                .cdn_size(40),
        )
        .child(
            gradient_text()
                .color(move || color_member.top_color.clone())
                .text(move || text_member.display_name.clone()),
        )
}
