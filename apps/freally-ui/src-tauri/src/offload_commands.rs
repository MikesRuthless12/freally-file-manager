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

/// `render_offload_template(format, src, dst, opts)` — render a single
/// deployment template the user pastes into their cloud's console.
/// Pure function (no side effects, no network) — the rendered string
/// is the only return value. Templates never embed credentials; the
/// VM relies on IAM-role / managed-identity / service-account access
/// the user provisions out-of-band.
#[tauri::command]
pub async fn render_offload_template(
    format: OffloadTemplateFormat,
    src: Backend,
    dst: Backend,
    opts: OffloadOpts,
) -> Result<String, String> {
    let body = match format {
        OffloadTemplateFormat::CloudInit => render_cloudinit_template(&src, &dst, &opts),
        OffloadTemplateFormat::AwsTerraform => render_aws_terraform(&src, &dst, &opts),
        OffloadTemplateFormat::AzArm => render_az_arm(&src, &dst, &opts),
        OffloadTemplateFormat::GcpDeployment => render_gcp_deployment(&src, &dst, &opts),
    };
    Ok(body)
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

    #[tokio::test]
    async fn render_offload_template_cloudinit_contains_aws_s3_cp() {
        let src = s3_backend("src", "bucket-a");
        let dst = s3_backend("dst", "bucket-b");
        let body = render_offload_template(
            OffloadTemplateFormat::CloudInit,
            src,
            dst,
            OffloadOpts::default(),
        )
        .await
        .expect("ok");
        assert!(body.contains("aws s3 cp"));
        assert!(body.contains("s3://bucket-a/"));
        assert!(body.contains("s3://bucket-b/"));
    }

    #[tokio::test]
    async fn render_offload_template_aws_terraform_contains_provider_block() {
        let src = s3_backend("src", "bucket-a");
        let dst = s3_backend("dst", "bucket-b");
        let body = render_offload_template(
            OffloadTemplateFormat::AwsTerraform,
            src,
            dst,
            OffloadOpts::default(),
        )
        .await
        .expect("ok");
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
