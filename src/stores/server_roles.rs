use std::collections::HashMap;

use nsh_core::element::{Signal, signal};

use crate::{
    api::api_types::RawServerRole, ui::components::gradient_text::parse_gradient_shorthand,
};

#[derive(Clone, Debug, PartialEq, Eq, Default, nsh_core::element::JsObject)]
pub struct ServerRole {
    pub id: String,
    pub name: String,
    pub icon: Option<String>,
    pub order: i32,
    pub hex_color: Option<String>,
    pub font: Option<i32>,
    pub created_by_id: String,
    pub permissions: i32,
    pub server_id: String,
    pub hide_role: bool,
    pub bot_role: Option<bool>,
    pub apply_on_join: Option<bool>,
}

impl From<RawServerRole> for ServerRole {
    fn from(raw: RawServerRole) -> Self {
        Self {
            id: raw.id,
            name: raw.name,
            icon: raw.icon,
            order: raw.order,
            hex_color: raw.hex_color,
            font: raw.font,
            created_by_id: raw.created_by_id,
            permissions: raw.permissions,
            server_id: raw.server_id,
            hide_role: raw.hide_role,
            bot_role: raw.bot_role,
            apply_on_join: raw.apply_on_join,
        }
    }
}

#[derive(Clone, Copy)]
pub struct ServerRoleStore {
    by_server_id: Signal<HashMap<String, HashMap<String, ServerRole>>>,
}

impl ServerRoleStore {
    pub fn new() -> Self {
        Self {
            by_server_id: signal(HashMap::new()),
        }
    }

    pub fn by_server_id(&self) -> Signal<HashMap<String, HashMap<String, ServerRole>>> {
        self.by_server_id
    }

    pub fn insert(&self, role: ServerRole) {
        self.by_server_id.update(|servers| {
            servers
                .entry(role.server_id.clone())
                .or_default()
                .insert(role.id.clone(), role);
        });
    }
}
