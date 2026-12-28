use super::*;

impl Manager {
    // ! The local API's own tokens, independent from the dashboard's
    // password session (which always counts as `admin`).
    pub fn local_api_tokens(&self) -> Result<Vec<LocalApiTokenView>> {
        Ok(self
            .local_api_tokens
            .list(&self.store)?
            .into_iter()
            .map(local_api_token_view)
            .collect())
    }

    pub fn create_local_api_token(
        &self,
        request: CreateLocalApiTokenRequest,
    ) -> Result<CreateLocalApiTokenResponse> {
        let permissions: Permissions = match request.preset {
            Some(preset) => preset.to_preset().permissions(),
            None => request
                .permissions
                .into_iter()
                .map(LocalApiPermission::to_permission)
                .collect(),
        };

        if permissions.is_empty() {
            return Err(Error::InvalidRequest(
                "a token needs a preset or at least one permission".to_owned(),
            ));
        }

        let allowlist = IpAllowlist::parse(request.allowlist.iter().map(String::as_str))
            .map_err(|error| Error::InvalidRequest(error.to_string()))?;
        let minted = self.local_api_tokens.mint(
            &self.store,
            NewToken {
                name: request.name,
                permissions,
                allowlist,
                expiry: request.expiry.to_expiry(),
            },
            Timestamp::now(),
        )?;

        Ok(CreateLocalApiTokenResponse {
            secret: minted.secret.expose().to_owned(),
            token: local_api_token_view(minted.token),
        })
    }

    pub fn revoke_every_local_api_token(&self) -> Result<usize> {
        let tokens = self.local_api_tokens.list(&self.store)?;

        for token in &tokens {
            self.revoke_local_api_token(&token.id)?;
        }

        Ok(tokens.len())
    }

    pub fn revoke_local_api_token(&self, id: &str) -> Result<LocalApiTokenView> {
        let revoked = self
            .local_api_tokens
            .revoke(&self.store, id)?
            .ok_or_else(|| Error::InvalidRequest("unknown token".to_owned()))?;
        let _ = self.token_revocations.send(id.to_owned());

        Ok(local_api_token_view(revoked))
    }

    // ! Collapsed to the dashboard's own "session expired" code for every
    // reason short of a missing permission: a precise reason would let a
    // caller probe a token it does not hold.
    pub fn authenticate_local_api_token(
        &self,
        presented: &str,
        ip: IpAddr,
        required: impl Into<Option<Permission>>,
    ) -> Result<AuthenticatedToken> {
        let token = self
            .local_api_tokens
            .authenticate(&self.store, presented, ip, required, Timestamp::now())?
            .map_err(|denied| match denied {
                Denied::MissingPermission(permission) => {
                    Error::MissingPermission(permission.to_string())
                }
                Denied::UnknownToken | Denied::Expired | Denied::AddressNotAllowed => {
                    Error::TokenRejected
                }
            })?;

        Ok(AuthenticatedToken {
            id: token.id,
            permissions: token.permissions,
            expires_at: token.expires_at,
        })
    }

    pub fn local_api_webhooks(&self) -> Result<Vec<WebhookView>> {
        Ok(self
            .store
            .local_api_webhooks()?
            .into_iter()
            .map(webhook_view)
            .collect())
    }

    pub fn create_webhook(&self, request: CreateWebhookRequest) -> Result<CreateWebhookResponse> {
        WebhookTarget::new(&request.url, request.allow_private)
            .map_err(|error| Error::InvalidRequest(error.to_string()))?;
        known_event_names(&request.events)?;

        let vault_guard = read_locked(&self.vault);
        let vault = vault_guard.as_ref().ok_or(Error::VaultLocked)?;
        let secret = WebhookSecret::generate();
        let record = WebhookRecord {
            id: hex::encode(rand::random::<[u8; 8]>()),
            url: request.url,
            events: request.events,
            enabled: true,
            allow_private: request.allow_private,
            created_at: Timestamp::now(),
        };

        self.store
            .insert_local_api_webhook(&record, secret.to_secret().expose(), vault)?;

        Ok(CreateWebhookResponse {
            secret: secret.to_secret().expose().to_owned(),
            webhook: webhook_view(record),
        })
    }

    pub fn update_webhook(&self, request: UpdateWebhookRequest) -> Result<()> {
        let webhooks = self.store.local_api_webhooks()?;
        let existing = webhooks
            .iter()
            .find(|webhook| webhook.id == request.id)
            .ok_or_else(|| Error::InvalidRequest("unknown webhook".to_owned()))?;

        if let Some(url) = &request.url {
            WebhookTarget::new(url, existing.allow_private)
                .map_err(|error| Error::InvalidRequest(error.to_string()))?;
        }

        if let Some(events) = &request.events {
            known_event_names(events)?;
        }

        let changed = self.store.update_local_api_webhook(
            &request.id,
            request.url.as_deref(),
            request.events.as_deref(),
            request.enabled,
        )?;

        if changed {
            let _ = self.webhook_changes.send(WebhookChange::One(request.id));

            Ok(())
        } else {
            Err(Error::InvalidRequest(
                "nothing to update: give at least one field".to_owned(),
            ))
        }
    }

    pub fn delete_webhook(&self, id: &str) -> Result<()> {
        if self.store.delete_local_api_webhook(id)? {
            let _ = self
                .webhook_changes
                .send(WebhookChange::Removed(id.to_owned()));

            Ok(())
        } else {
            Err(Error::InvalidRequest("unknown webhook".to_owned()))
        }
    }

    pub fn regenerate_webhook_secret(&self, id: &str) -> Result<RegenerateWebhookSecretResponse> {
        let vault_guard = read_locked(&self.vault);
        let vault = vault_guard.as_ref().ok_or(Error::VaultLocked)?;
        let secret = WebhookSecret::generate();

        if self
            .store
            .regenerate_webhook_secret(id, secret.to_secret().expose(), vault)?
        {
            let _ = self.webhook_changes.send(WebhookChange::One(id.to_owned()));

            Ok(RegenerateWebhookSecretResponse {
                secret: secret.to_secret().expose().to_owned(),
            })
        } else {
            Err(Error::InvalidRequest("unknown webhook".to_owned()))
        }
    }

    // ! Used by `miner-server`'s webhook dispatcher: every enabled webhook
    // subscribed to `event` (an empty filter subscribes to everything),
    // with its target validated again (a URL once private may no longer be
    // allowed if the user later disables private addresses) and its secret
    // unsealed. Silently drops a webhook the vault cannot currently open
    // (locked) rather than failing the whole batch.
    pub fn webhook_targets_for(&self, event: &str) -> Vec<WebhookParts> {
        let Ok(webhooks) = self.store.local_api_webhooks() else {
            return Vec::new();
        };
        let vault = read_locked(&self.vault).as_ref().cloned();
        let Some(vault) = vault else {
            return Vec::new();
        };

        webhooks
            .into_iter()
            .filter(|webhook| {
                webhook.enabled
                    && (webhook.events.is_empty() || webhook.events.iter().any(|e| e == event))
            })
            .filter_map(|webhook| self.webhook_delivery_parts(webhook, &vault))
            .collect()
    }

    // ! Used by the "send a test event" button: the one webhook regardless
    // of its event filter, but still only when enabled and its target and
    // vault are both currently usable.
    pub fn webhook_target_by_id(&self, id: &str) -> Option<WebhookParts> {
        let webhooks = self.store.local_api_webhooks().ok()?;
        let webhook = webhooks
            .into_iter()
            .find(|webhook| webhook.id == id && webhook.enabled)?;
        let vault = read_locked(&self.vault).as_ref().cloned()?;

        self.webhook_delivery_parts(webhook, &vault)
    }

    pub(super) fn webhook_delivery_parts(
        &self,
        webhook: WebhookRecord,
        vault: &Vault,
    ) -> Option<WebhookParts> {
        let target = WebhookTarget::new(&webhook.url, webhook.allow_private).ok()?;
        let secret_text = self.store.webhook_secret(&webhook.id, vault).ok()??;
        let secret = WebhookSecret::parse(&secret_text).ok()?;

        Some(WebhookParts {
            id: webhook.id,
            target,
            secret,
        })
    }
}
