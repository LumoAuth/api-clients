# OAuthClientWrite

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | Option<**String**> |  | [optional]
**redirect_uris** | Option<**Vec<String>**> | https, an http loopback address, or a custom native scheme. | [optional]
**scopes** | Option<**Vec<String>**> |  | [optional]
**grant_types** | Option<**Vec<String>**> | At least one grant type. urn:openid:params:grant-type:ciba goes together with cibaEnabled. | [optional]
**is_confidential** | Option<**bool**> | false makes a public client (no secret, PKCE). | [optional]
**requires_pkce** | Option<**bool**> |  | [optional]
**ciba_enabled** | Option<**bool**> | Needs a confidential client and the ciba plan feature. When it is not sent, the CIBA grant type in grantTypes turns it on, and a list without it turns it off for a client that had it. | [optional]
**allowed_origins** | Option<**Vec<String>**> | Browser CORS origins: http or https, a host, no path, query or fragment. Stored as scheme://host[:port]. | [optional]
**post_logout_redirect_uris** | Option<**Vec<String>**> | Addresses that the end-session endpoint may return to (post_logout_redirect_uri). Same schemes as redirectUris. | [optional]
**frontchannel_logout_uri** | Option<**String**> | OIDC Front-Channel Logout 1.0: scheme, host and port of a redirect URI, no fragment. | [optional]
**backchannel_logout_uri** | Option<**String**> | OIDC Back-Channel Logout 1.0: an https address without a fragment. Logout tokens are sent only to public addresses. | [optional]
**gdpr_webhook_url** | Option<**String**> | https address that receives a POST request when the data of a user of this client was erased, corrected or restricted (GDPR Article 19). The notice names the user id only. Sent only to public addresses. | [optional]
**gdpr_contact_email** | Option<**String**> | Mailbox for the same notices, used when gdprWebhookUrl is not set. | [optional]
**access_token_format** | Option<**String**> | Format of the access tokens that the client receives. | [optional]
**token_endpoint_auth_method** | Option<**String**> | How the client authenticates at the token endpoint. client_secret_post is stored as client_secret_basic (both are accepted). A public client cannot use private_key_jwt; with a secret method it is stored as none. private_key_jwt needs jwksUri or jwks. | [optional]
**jwks_uri** | Option<**String**> | https address of the client's public keys. | [optional]
**jwks** | Option<[**std::collections::HashMap<String, serde_json::Value>**](serde_json::Value.md)> | The client's public keys, inline (a JWKS with public keys only). | [optional]
**fapi_mode** | Option<**String**> | FAPI 2.0 security profile (plan feature fapi). A profile needs private_key_jwt with keys, or attestation-based client authentication, requires PAR and DPoP and turns requirePar and dpopBoundAccessTokens on. Setting it to disabled turns both off again unless the same request sets them. | [optional]
**require_par** | Option<**bool**> | Require pushed authorization requests (RFC 9126). | [optional]
**dpop_bound_access_tokens** | Option<**bool**> | Require DPoP-bound access tokens (RFC 9449; plan feature dpop). | [optional]
**attestation_based_auth_enabled** | Option<**bool**> | Attestation-based client authentication; needs attesterIssuer and attesterJwksUri. | [optional]
**attester_issuer** | Option<**String**> |  | [optional]
**attester_jwks_uri** | Option<**String**> | https address of the attester's public keys. | [optional]
**token_exchange_enabled** | Option<**bool**> | Allow token exchange (RFC 8693) for this client. | [optional]
**audience_uris** | Option<**Vec<String>**> | Resource indicators (RFC 8707) that the client may request with resource: https (http for localhost and private networks), no fragment. An entry that ends with / also allows the addresses below it. null or [] = any. | [optional]
**authorization_details_types** | Option<**Vec<String>**> | The organization's authorization details types (RFC 9396) that the client may request with authorization_details in a user sign-in. Only types that the organization defined; null or [] = none. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


