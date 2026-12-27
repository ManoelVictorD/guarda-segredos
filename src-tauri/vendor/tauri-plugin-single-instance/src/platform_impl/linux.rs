// Copyright 2019-2023 Tauri Programme within The Commons Conservancy
// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: MIT
//
// Fork vendorizado no guarda-segredos: adaptado do zbus 5 (API
// bloqueante) para o zbus 6.9 (API assincrona executada com
// zbus::block_on), por causa do RUSTSEC-2026-0724 na linha 5.x.
// Comportamento, nome D-Bus e callback identicos ao original.

#[cfg(feature = "semver")]
use crate::semver_compat::semver_compat_string;

use crate::{SingleInstanceCallback, manage_instance_lock};
use tauri::{
    AppHandle, Resource, Runtime,
    plugin::{self, TauriPlugin},
};
use zbus::{Connection, ObjectPath, interface, names::WellKnownName};

/// Owns the D-Bus name, released when the app exits (see [`crate::destroy`]).
struct InstanceLock {
    connection: Connection,
    name: String,
}

impl Resource for InstanceLock {}

impl Drop for InstanceLock {
    fn drop(&mut self) {
        if let Ok(name) = WellKnownName::try_from(self.name.as_str()) {
            let connection = self.connection.clone();
            let _ = zbus::block_on(async move {
                if let Ok(proxy) = zbus::fdo::DBusProxy::new(&connection).await {
                    let _ = proxy.release_name(name).await;
                }
            });
        }
    }
}

struct SingleInstanceDBus<R: Runtime> {
    callback: Box<SingleInstanceCallback<R>>,
    app_handle: AppHandle<R>,
}

#[interface(name = "org.SingleInstance.DBus")]
impl<R: Runtime> SingleInstanceDBus<R> {
    fn execute_callback(&mut self, argv: Vec<String>, cwd: String) {
        (self.callback)(&self.app_handle, argv, cwd);
    }
}

pub fn init<R: Runtime>(
    callback: Box<SingleInstanceCallback<R>>,
    dbus_id: Option<String>,
) -> TauriPlugin<R> {
    plugin::Builder::new("single-instance")
        .setup(move |app, _api| {
            let mut dbus_name = dbus_id.unwrap_or_else(|| app.config().identifier.clone());
            dbus_name.push_str(".SingleInstance");

            #[cfg(feature = "semver")]
            {
                dbus_name.push('_');
                dbus_name.push_str(semver_compat_string(&app.package_info().version).as_str());
            }

            let mut dbus_path = dbus_name.replace('.', "/").replace('-', "_");
            if !dbus_path.starts_with('/') {
                dbus_path = format!("/{dbus_path}");
            }

            // No zbus 5, nome e caminho invalidos falhavam ja no
            // builder e propagavam como erro de inicializacao do
            // plugin; no zbus 6 o erro so aparece no build. Validar
            // aqui preserva exatamente esse comportamento.
            WellKnownName::try_from(dbus_name.as_str())?;
            ObjectPath::try_from(dbus_path.as_str())?;

            let single_instance_dbus = SingleInstanceDBus {
                callback,
                app_handle: app.clone(),
            };

            // Endereco de sessao invalido ou barramento indisponivel
            // chegam como erro do build no zbus 6 e seguem o mesmo
            // caminho do original: avisar e lancar normalmente.
            let build_result = zbus::block_on(
                zbus::connection::Builder::session()
                    .name(dbus_name.as_str())
                    .replace_existing_names(false)
                    .allow_name_replacements(false)
                    .serve_at(dbus_path.as_str(), single_instance_dbus)
                    .build(),
            );

            match build_result {
                Ok(connection) => {
                    manage_instance_lock(
                        app,
                        InstanceLock {
                            connection,
                            name: dbus_name,
                        },
                    );
                }
                Err(zbus::Error::NameTaken) => {
                    zbus::block_on(async {
                        let connection = Connection::session().await?;
                        connection
                            .call_method(
                                Some(dbus_name.as_str()),
                                dbus_path.as_str(),
                                Some("org.SingleInstance.DBus"),
                                "ExecuteCallback",
                                &(
                                    std::env::args_os()
                                        .map(|arg| arg.to_string_lossy().into_owned())
                                        .collect::<Vec<String>>(),
                                    std::env::current_dir()
                                        .unwrap_or_default()
                                        .to_string_lossy()
                                        .as_ref(),
                                ),
                            )
                            .await
                            .map_err(|error| {
                                format!(
                                    "failed to forward arguments to the running instance: {error}"
                                )
                            })?;
                        Ok::<(), Box<dyn std::error::Error>>(())
                    })?;
                    // Exit successfully only after the primary accepted the arguments.
                    app.cleanup_before_exit();
                    std::process::exit(0);
                }
                Err(error) => {
                    // Without a session bus there is no way to find other instances.
                    tracing::warn!(
                        "single-instance: D-Bus session bus unavailable, launching normally: {error}"
                    );
                    return Ok(());
                }
            }

            Ok(())
        })
        .build()
}
