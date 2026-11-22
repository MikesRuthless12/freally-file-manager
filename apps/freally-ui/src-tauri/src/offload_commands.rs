//! Phase 40 Part B — Tauri IPC command for the cloud-VM offload-template
//! wizard. (The SMB compression probe's command was retired at the RC
//! wiring check, 2026-11-18: no pane showed it.)
//!
//! - `render_offload_template(format, src, dst, opts)` returns the
//!   rendered template body the user pastes into their cloud
//!   provider's console / `terraform apply`. Four formats:
//!   `cloud-init` / `aws-terraform` / `az-arm` / `gcp-deployment`.
//!   Templates do not embed credentials — see
//!   [`freally_cloud::offload`] for the threat model.

use freally_cloud::backend::Backend;
use freally_cloud::offload::{
    OffloadOpts, render_aws_terraform, render_az_arm, render_cloudinit_template,
    render_gcp_deployment,
};
use serde::{Deserialize, Serialize};

/// Wire-stable selector for the four output formats. Mirrors the
/// `OffloadTemplateFormat` Svelte enum in `RemotesTab.svelte`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum OffloadTemplateFormat {
    /// Generic cloud-init user-data YAML.
    CloudInit,
    /// AWS-flavoured Terraform HCL.
    AwsTerraform,
    /// Azure Resource Manager JSON deployment.
    AzArm,
    /// Google Cloud Deployment Manager YAML.
    GcpDeployment,
}

/// A remote as the window sends it: the Remotes tab's own form, the same
/// `BackendDto` `list_backends` gives it (RC mark, 2026-11-18: the command
/// took the engine's `Backend`, whose config the window's form never
/// matches, and refused every remote).
pub type RemoteArg = crate::cloud_commands::BackendDto;

/// The engine's `Backend` for the window's form, read as `add_backend` reads it.
fn remote_of(arg: RemoteArg) -> Result<Backend, String> {
    let entry = crate::cloud_commands::dto_to_entry(&arg)
        .ok_or_else(|| "invalid backend config".to_string())?;
    crate::cloud_commands::entry_to_cloud_backend(&entry).map_err(|e| e.to_string())
}

/// One template body for two remotes.
fn render(
    format: OffloadTemplateFormat,
    src: &Backend,
    dst: &Backend,
    opts: &OffloadOpts,
) -> String {
    match format {
        OffloadTemplateFormat::CloudInit => render_cloudinit_template(src, dst, opts),
        OffloadTemplateFormat::AwsTerraform => render_aws_terraform(src, dst, opts),
        OffloadTemplateFormat::AzArm => render_az_arm(src, dst, opts),
        OffloadTemplateFormat::GcpDeployment => render_gcp_deployment(src, dst, opts),
    }
}

/// `render_offload_template(format, src, dst, opts)` — render a single
/// deployment template the user pastes into their cloud's console.
/// Pure function (no side effects, no network) — the rendered string
/// is the only return value. Templates never embed credentials; the
/// VM relies on IAM-role / managed-identity / service-account access
/// the user provisions out-of-band.
#[tauri::command]
pub async fn render_offload_template(
    format: OffloadTemplateFormat,
    src: RemoteArg,
    dst: RemoteArg,
    opts: OffloadOpts,
) -> Result<String, String> {
    let (src, dst) = (remote_of(src)?, remote_of(dst)?);
    Ok(render(format, &src, &dst, &opts))
}

#[cfg(test)]
mod tests {
    use super::*;
    use freally_cloud::backend::{BackendConfig, BackendKind, S3Config};

    fn s3_backend(name: &str, bucket: &str) -> Backend {
        Backend {
            name: name.to_string(),
            kind: BackendKind::S3,
            config: BackendConfig::S3(S3Config {
                bucket: bucket.to_string(),
                region: "us-east-1".to_string(),
                endpoint: String::new(),
                root: String::new(),
            }),
        }
    }

    /// RC mark, 2026-11-18 (build 4's app leg, `@settings.remotes-manage`):
    /// the Remotes tab sends each remote as it lists them, `{ name, kind,
    /// config }` with the flat form fields; the command refused every one
    /// ("missing field `kind`") and the wizard showed the error as its
    /// template.
    #[tokio::test]
    async fn a_remote_as_the_window_sends_it_renders_a_template() {
        let wire = |name: &str, root: &str| {
            serde_json::json!({
                "name": name,
                "kind": "local-fs",
                "config": {
                    "root": root, "bucket": "", "region": "", "endpoint": "",
                    "container": "", "accountName": "", "serviceAccount": "",
                    "clientId": "", "host": "", "username": "", "port": 0
                }
            })
        };
        let src: RemoteArg =
            serde_json::from_value(wire("leg-src", "D:\\from")).expect("the window's form");
        let dst: RemoteArg =
            serde_json::from_value(wire("leg-dst", "E:\\to")).expect("the window's form");
        let body = render_offload_template(
            OffloadTemplateFormat::CloudInit,
            src,
            dst,
            OffloadOpts::default(),
        )
        .await
        .expect("rendered");
        assert!(
            body.contains("#cloud-config"),
            "a cloud-init template: {body}"
        );
    }

    #[test]
    fn render_offload_template_cloudinit_contains_aws_s3_cp() {
        let src = s3_backend("src", "bucket-a");
        let dst = s3_backend("dst", "bucket-b");
        let body = render(
            OffloadTemplateFormat::CloudInit,
            &src,
            &dst,
            &OffloadOpts::default(),
        );
        assert!(body.contains("aws s3 cp"));
        assert!(body.contains("s3://bucket-a/"));
        assert!(body.contains("s3://bucket-b/"));
    }

    #[test]
    fn render_offload_template_aws_terraform_contains_provider_block() {
        let src = s3_backend("src", "bucket-a");
        let dst = s3_backend("dst", "bucket-b");
        let body = render(
            OffloadTemplateFormat::AwsTerraform,
            &src,
            &dst,
            &OffloadOpts::default(),
        );
        assert!(body.contains("provider \"aws\""));
    }

    #[test]
    fn template_format_serde_round_trip() {
        for &fmt in &[
            OffloadTemplateFormat::CloudInit,
            OffloadTemplateFormat::AwsTerraform,
            OffloadTemplateFormat::AzArm,
            OffloadTemplateFormat::GcpDeployment,
        ] {
            let json = serde_json::to_string(&fmt).expect("ser");
            let back: OffloadTemplateFormat = serde_json::from_str(&json).expect("de");
            assert_eq!(fmt, back);
        }
    }
}
