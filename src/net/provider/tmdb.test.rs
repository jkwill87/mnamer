//! Verifies TMDb candidate searches and normalization.

use super::*;

#[test]
fn parses_year_prefix() {
    assert_eq!(parse_year("1999-10-15"), Some(1999));
    assert_eq!(parse_year("N/A"), None);
}

#[tokio::test]
async fn title_search_keeps_the_year_on_each_page_and_only_relaxes_empty_searches() {
    use crate::net::endpoint::ApiClient;
    use serde_json::json;
    use std::sync::{Arc, Mutex};

    for (year, expected) in [
        (Some(2018), vec![(Some(2018), 1), (Some(2018), 2)]),
        (Some(2019), vec![(Some(2019), 1), (None, 1), (None, 2)]),
        (None, vec![(None, 1), (None, 2)]),
    ] {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let requests = calls.clone();
        let client = ApiClient::mock_json(move |request| {
            let params = request
                .url()
                .query_pairs()
                .collect::<std::collections::HashMap<_, _>>();
            let filter = params.get("year").map(|year| year.parse::<u16>().unwrap());
            let page = params["page"].parse::<u32>().unwrap();
            requests.lock().unwrap().push((filter, page));
            if filter == Some(2019) {
                return json!({"page": 1, "results": [], "total_pages": 0, "total_results": 0});
            }
            json!({
                "page": page,
                "results": [{"id": page, "title": "Halloween"}],
                "total_pages": 2,
                "total_results": 2,
            })
        });
        let registry = ProviderRegistry::new(client).with_api_key(ProviderKind::Tmdb, "test");
        let query = Metadata {
            name: Some("Halloween".into()),
            year,
            ..Metadata::default()
        };

        let candidates = search(&registry, &query, 5).await.unwrap();
        assert_eq!(candidates.len(), 2);
        assert_eq!(*calls.lock().unwrap(), expected);
    }
}
