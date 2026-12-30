//! Verifies the intentional pre-1.0 public module layout.

use mediakit::meta::fields::LanguageTag;
use mnamer::cli::output::{CommandResult, CommandStatus};
use mnamer::config::ApiKeys;
use mnamer::execute::output::{ExecutionData, ExecutionSummary};
use mnamer::execute::{Action, MatchOrigin, Operation, OperationOutcome};
use mnamer::media::{Metadata, SubtitleDisposition, SubtitleFilename};
use mnamer::net::endpoint::ApiClient;
use mnamer::net::provider::{CandidateSource, ProviderKind, ProviderRegistry};
use std::path::Path;
use std::path::PathBuf;

#[test]
fn cohesive_public_paths_are_reachable() {
    let api_keys = ApiKeys {
        tmdb: Some("configured".to_owned()),
        ..ApiKeys::default()
    };
    assert_eq!(api_keys.get(ProviderKind::Tmdb), Some("configured"));
    assert_eq!(api_keys.get(ProviderKind::Tvmaze), None);

    let client = ApiClient::without_cache().unwrap();
    let registry = ProviderRegistry::new(client);
    let _source: &dyn CandidateSource = &registry;
    let mut operation =
        Operation::unresolved(0, PathBuf::from("Apex.2026.mkv"), Metadata::default());
    operation.provider = Some(ProviderKind::Tmdb);
    operation.match_origin = Some(MatchOrigin::Provider);
    operation.outcome = OperationOutcome::Ready;
    let summary = ExecutionSummary::from_operations(1, std::slice::from_ref(&operation));
    let result = CommandResult::new(
        "copy",
        CommandStatus::Ok,
        ExecutionData {
            action: Action::Copy,
            test: true,
            summary,
            operations: vec![operation],
        },
    );

    assert_eq!(result.data.summary.ready, 1);
    let json = serde_json::to_value(&result).unwrap();
    assert!(json["data"].get("items").is_some());
    assert!(json["data"].get("operations").is_none());
    assert_eq!(json["data"]["action"], "copy");
    assert_eq!(json["data"]["test"], true);

    let subtitle = SubtitleFilename::parse(Path::new("Rango.pt-BR.forced.srt")).unwrap();
    assert!(matches!(
        subtitle.language,
        Some(LanguageTag::Language(language)) if language.iso_639_1 == "pt"
    ));
    let disposition: Option<SubtitleDisposition> = subtitle.dispositions.first().copied();
    assert_eq!(disposition, Some(SubtitleDisposition::Forced));
}

#[tokio::test]
async fn tmdb_external_lookup_rejects_retired_id_source() {
    use mnamer::net::endpoint::{EndpointError, tmdb::tmdb_find};

    let client = ApiClient::without_cache().unwrap();
    let error = tmdb_find(&client, "", "1234", "tvdb_id", None)
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        EndpointError::InvalidRequest { status: 0, .. }
    ));
    assert!(error.to_string().contains("Use imdb_id"));
}

#[test]
fn preview_metadata_without_reading_subtitle_content() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("Arrival.2016.srt");
    std::fs::write(
        &path,
        "1\n00:00:01,000 --> 00:00:04,000\nBonjour tout le monde. Nous attendons le train du matin à la gare. Cette histoire continue avec plusieurs phrases clairement écrites en français.\n",
    )
    .unwrap();

    let preview = Metadata::inspect_with_file_content(&path, None, false);
    assert_eq!(preview.name.as_deref(), Some("Arrival"));
    assert_eq!(preview.year, Some(2016));
    assert_eq!(preview.language_sub, None);
    assert_eq!(
        Metadata::inspect(&path, None).language_sub.as_deref(),
        Some("fr")
    );
}
