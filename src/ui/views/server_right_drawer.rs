use std::collections::{HashMap, HashSet};

use nsh_core::element::{IntoElement, ParentElement, component};
use nsh_core::prelude::*;

use crate::stores::channels::Channel;
use crate::stores::server_members::ServerMember;
use crate::stores::server_roles::ServerRole;
use crate::stores::servers::Server;
use crate::stores::store::Store;
use crate::stores::user_presences::UserPresence;
use crate::theme;
use crate::ui::components::avatar::avatar;
use crate::ui::components::basic_item::basic_item;
use crate::ui::components::gradient_text::gradient_text;
use crate::ui::hooks::current_server::CurrentServerHook;

#[derive(Clone, PartialEq)]
enum DrawerRow {
    RoleHeader {
        server_id: String,
        role_id: String,
        name: String,
        count: usize,
    },
    Member {
        server_id: String,
        member: ServerMember,
    },
}

#[derive(Clone, PartialEq)]
struct PreparedMember {
    member: ServerMember,
    display_name: String,
    role_id: String,
    is_offline: bool,
}

#[derive(Clone, PartialEq)]
struct PreparedServer {
    server: Server,
    roles: HashMap<String, ServerRole>,
    ordered_roles: Vec<ServerRole>,
    members: Vec<PreparedMember>,
}

impl DrawerRow {
    fn key(&self) -> String {
        match self {
            Self::RoleHeader {
                server_id, role_id, ..
            } => format!("role:{server_id}:{role_id}"),
            Self::Member { server_id, member } => {
                format!("member:{server_id}:{}", member.user_id)
            }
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
    server: Server,
    roles: HashMap<String, ServerRole>,
    members: Vec<ServerMember>,
    presences: &HashMap<String, UserPresence>,
    store: Store,
) -> PreparedServer {
    let mut ordered_roles: Vec<ServerRole> = roles
        .values()
        .filter(|role| !role.hide_role)
        .cloned()
        .collect();
    ordered_roles.sort_by(|a, b| b.order.cmp(&a.order).then_with(|| a.id.cmp(&b.id)));

    let role_rank: HashMap<&str, usize> = ordered_roles
        .iter()
        .enumerate()
        .map(|(rank, role)| (role.id.as_str(), rank))
        .collect();

    let mut members: Vec<PreparedMember> = members
        .into_iter()
        .map(|member| {
            let role_id = member
                .role_ids
                .iter()
                .filter_map(|role_id| role_rank.get(role_id.as_str()).map(|rank| (*rank, role_id)))
                .min_by_key(|(rank, _)| *rank)
                .map(|(_, role_id)| role_id.clone())
                .unwrap_or_else(|| server.default_role_id.clone());
            let is_offline = presences
                .get(&member.user_id)
                .map_or(true, |presence| presence.status == 0);
            let display_name = member
                .nickname
                .clone()
                .or_else(|| member.user(store).map(|user| user.username))
                .unwrap_or_default()
                .to_lowercase();

            PreparedMember {
                member,
                display_name,
                role_id,
                is_offline,
            }
        })
        .collect();
    members.sort_by(|a, b| a.display_name.cmp(&b.display_name));

    PreparedServer {
        server,
        roles,
        ordered_roles,
        members,
    }
}

fn build_rows(prepared: &PreparedServer, channel: &Channel) -> Vec<DrawerRow> {
    let channel_permissions = channel.permissions.as_deref().unwrap_or(&[]);
    let permission_by_role: HashMap<&str, i32> = channel_permissions
        .iter()
        .map(|permission| (permission.role_id.as_str(), permission.permissions))
        .collect();
    let permission_for = |role_id: &str| permission_by_role.get(role_id).copied().unwrap_or(0);

    let default_is_public = has_bit(
        permission_for(&prepared.server.default_role_id),
        PUBLIC_CHANNEL,
    ) || prepared
        .roles
        .get(&prepared.server.default_role_id)
        .is_some_and(|role| has_bit(role.permissions, ROLE_ADMIN));

    let mut visible_role_ids: HashSet<&str> = channel_permissions
        .iter()
        .filter(|permission| has_bit(permission.permissions, PUBLIC_CHANNEL))
        .map(|permission| permission.role_id.as_str())
        .collect();
    visible_role_ids.extend(
        prepared
            .roles
            .values()
            .filter(|role| has_bit(role.permissions, ROLE_ADMIN))
            .map(|role| role.id.as_str()),
    );

    let mut groups: HashMap<String, Vec<ServerMember>> = HashMap::new();
    let mut offline = Vec::new();

    for prepared_member in &prepared.members {
        let member = &prepared_member.member;
        let can_view = member.user_id == prepared.server.created_by_id
            || default_is_public
            || member
                .role_ids
                .iter()
                .any(|role_id| visible_role_ids.contains(role_id.as_str()));
        if !can_view {
            continue;
        }

        if prepared_member.is_offline {
            offline.push(member.clone());
        } else {
            groups
                .entry(prepared_member.role_id.clone())
                .or_default()
                .push(member.clone());
        }
    }

    let mut rows = Vec::new();

    for role in &prepared.ordered_roles {
        if let Some(group) = groups.remove(&role.id) {
            if !group.is_empty() {
                rows.push(DrawerRow::RoleHeader {
                    server_id: prepared.server.id.clone(),
                    role_id: role.id.clone(),
                    name: role.name.clone(),
                    count: group.len(),
                });
                rows.extend(group.into_iter().map(|member| DrawerRow::Member {
                    server_id: prepared.server.id.clone(),
                    member,
                }));
            }
        }
    }

    if !offline.is_empty() {
        rows.push(DrawerRow::RoleHeader {
            server_id: prepared.server.id.clone(),
            role_id: "offline".to_owned(),
            name: "Offline".to_owned(),
            count: offline.len(),
        });
        rows.extend(offline.into_iter().map(|member| DrawerRow::Member {
            server_id: prepared.server.id.clone(),
            member,
        }));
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
        DrawerRow::Member { member, .. } => {
            member_item().member(move || member.clone()).into_element()
        }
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

    let selected_server_id = servers_store.selected_id();
    let selected_channel_id = channels_store.selected_id();

    let prepared = computed(move || {
        let Some(server_id) = selected_server_id.get() else {
            return None;
        };

        let server = servers_store
            .by_id()
            .with(|servers| servers.get(&server_id).cloned());
        let Some(server) = server else {
            return None;
        };

        let members = members_store.server_members_vec(&server_id);
        let roles = current_server
            .sorted_roles()
            .get()
            .into_iter()
            .map(|role| (role.id.clone(), role))
            .collect();

        Some(
            presences_store
                .by_id()
                .with(|presences| prepare_server(server, roles, members, presences, store)),
        )
    });

    let rows = computed(move || {
        let Some(channel_id) = selected_channel_id.get() else {
            return Vec::new();
        };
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
            if channel.server_id.as_deref() != Some(prepared.server.id.as_str()) {
                return Vec::new();
            }

            build_rows(prepared, &channel)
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

#[derive(Clone, PartialEq, Props)]
struct MemberItemProps {
    member: Prop<ServerMember>,
}
#[component]
fn MemberItem(props: MemberItemProps) -> impl IntoElement {
    let store = use_context::<Store>().expect("Store context missing");
    let current_server_hook = use_context::<CurrentServerHook>().expect("Store context missing");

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
                .avatar(move || props.member.get().user(store).unwrap_or_default().avatar)
                .hex_color(move || props.member.get().user(store).unwrap_or_default().hex_color)
                .size_8()
                .cdn_size(40),
        )
        .child(
            gradient_text()
                .color(move || {
                    let member = props.member.get();
                    member.top_color(&current_server_hook)
                })
                .text(move || {
                    let member = props.member.get();
                    member
                        .nickname
                        .clone()
                        .or_else(|| member.user(store).map(|user| user.username))
                        .unwrap_or_default()
                }),
        )
}
