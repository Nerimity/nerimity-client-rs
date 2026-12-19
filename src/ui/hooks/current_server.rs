use std::collections::HashMap;

use nsh_core::prelude::*;

use crate::stores::server_members::ServerMember;
use crate::stores::server_roles::ServerRole;
use crate::stores::store::Store;

#[derive(Clone, Copy)]
pub struct CurrentServerHook {
    current_sorted_roles: Memo<Vec<ServerRole>>,
    store: Store,
}

impl CurrentServerHook {
    pub fn new(store: Store) -> Self {
        let current_sorted_roles = computed(move || {
            let current_server_id = store.servers.selected_id().get();

            let Some(current_server_id) = current_server_id else {
                return Vec::new();
            };

            let mut roles: Vec<ServerRole> = store.server_roles.by_server_id().with(|servers| {
                servers
                    .get(&current_server_id)
                    .map(|map| map.values().cloned().collect())
                    .unwrap_or_default()
            });

            roles.sort_by(|a, b| b.order.cmp(&a.order).then_with(|| a.id.cmp(&b.id)));
            roles
        });

        // let current_server_member = computed(move || {
        //     let current_server_id = store.servers.selected_id().get();
        //     let Some(current_server_id) = current_server_id else {
        //         return None;
        //     };

        //     store.server_members.by_server_id().with(|server_members| {
        //         let members = server_members.get(&current_server_id);

        //         members.

        //     });

        //     None
        // });

        Self {
            store,
            current_sorted_roles,
        }
    }

    pub fn current_server_member_by_id(self, user_id: &str) -> Option<ServerMember> {
        let current_server_id = self.store.servers.selected_id().get()?;

        self.store
            .server_members
            .by_server_id()
            .with(|server_members| {
                server_members
                    .get(&current_server_id)
                    .and_then(|members| members.get(user_id))
                    .cloned()
            })
    }

    pub fn sorted_roles(&self) -> Memo<Vec<ServerRole>> {
        self.current_sorted_roles
    }
}
