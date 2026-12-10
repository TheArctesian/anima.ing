//! A read-only GraphQL query of a source (K-E1 Section 1a, R-NEW-socialpreview, PRJ-017): only a
//! document that the declaration lists goes out, as `POST {api_base}/graphql`.

use reqwest::{
    Url,
    header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE, HeaderValue},
};
use serde_json::json;
use source_exchange::{Declaration, Request, Target};

use super::{Answer, CHANGE_BODY_CAP, Fault, MEDIA_TYPE, Transport, bearer, read};
use crate::fleet::credentials::Secret;

const GRAPHQL_PATH: &str = "/graphql";

/// Whether `document` is, byte for byte, one that `declaration` lists.
fn declared(declaration: &Declaration, document: &str) -> bool {
    declaration.queries.contains(&document)
}

impl Transport {
    /// The address of the query of `request`, checked before a token is minted.
    ///
    /// # Errors
    /// [`Fault::Refused`] when `request` is not a query, its document is not declared, or the
    /// API base is not allowed.
    pub(in crate::engine::sources) fn query_url(
        &self,
        declaration: &Declaration,
        request: &Request,
    ) -> Result<Url, Fault> {
        let Target::Query { document, .. } = &request.target else {
            return Err(Fault::Refused);
        };
        if !declared(declaration, document) {
            return Err(Fault::Refused);
        }
        let path = Request::get(GRAPHQL_PATH, &[]).map_err(|_| Fault::Refused)?;
        self.url(declaration.api_base, &path)
    }

    /// Sends the query of `request` to `url` from [`Transport::query_url`], with the 8 MiB cap.
    pub(in crate::engine::sources) async fn query(
        &self,
        request: &Request,
        url: Url,
        token: &Secret,
    ) -> Result<Answer, Fault> {
        let Target::Query {
            document,
            variables,
        } = &request.target
        else {
            return Err(Fault::Refused);
        };
        let body = serde_json::to_vec(&json!({ "query": document, "variables": variables }))
            .map_err(|_| Fault::Refused)?;
        if body.len() > CHANGE_BODY_CAP {
            return Err(Fault::Refused);
        }
        let sent = self
            .client
            .post(url)
            .header(AUTHORIZATION, bearer(token.expose())?)
            .header(ACCEPT, HeaderValue::from_static(MEDIA_TYPE))
            .header(CONTENT_TYPE, HeaderValue::from_static("application/json"))
            .body(body);
        read(sent.send().await.map_err(|_| Fault::Network)?).await
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use source_exchange::Request;

    use super::declared;

    #[test]
    fn prj_017_only_a_declared_document_is_sent() {
        let declaration = provider_github::DECLARATION;
        let listed = declaration.queries[0];
        assert!(declared(&declaration, listed));
        let changed = format!("{listed} ");
        assert!(!declared(&declaration, &changed), "byte for byte");
        assert!(!declared(&declaration, "mutation { deleteRepository }"));
        assert!(!declared(&provider_dawarich::DECLARATION, listed));
        let request = Request::graphql(listed, json!({ "ids": [] }));
        assert_eq!(request.path, "/graphql");
    }

    /// The transport sends only declared documents, so a declared one that is not a read-only
    /// query would let a provider change the forge (PRJ-017).
    #[test]
    fn prj_017_each_registered_document_is_a_query() {
        for declaration in crate::DECLARATIONS {
            for document in declaration.queries {
                let rest = document.trim_start().strip_prefix("query");
                assert!(
                    rest.is_some_and(|rest| rest.starts_with([' ', '(', '{'])),
                    "{}: {document}",
                    declaration.key
                );
            }
        }
    }
}
