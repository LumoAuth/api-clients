# RegisterClientResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**client_id** | **String** |  | 
**client_secret** | Option<**String**> | Plaintext secret, shown once (confidential clients only). | [optional]
**client_secret_expires_at** | Option<**i32**> | Unix seconds; 0 = never expires (confidential clients only). | [optional]
**client_id_issued_at** | **i32** | Unix seconds. | 
**registration_access_token** | Option<**String**> | Bearer token for the client configuration endpoint, shown once. | [optional]
**registration_client_uri** | Option<**String**> |  | [optional]
**client_name** | Option<**String**> |  | 
**redirect_uris** | **Vec<String>** |  | 
**response_types** | **Vec<String>** |  | 
**grant_types** | **Vec<String>** |  | 
**application_type** | **String** |  | 
**token_endpoint_auth_method** | **String** |  | 
**contacts** | Option<**Vec<String>**> |  | [optional]
**client_uri** | Option<**String**> |  | [optional]
**logo_uri** | Option<**String**> |  | [optional]
**policy_uri** | Option<**String**> |  | [optional]
**tos_uri** | Option<**String**> |  | [optional]
**jwks_uri** | Option<**String**> |  | [optional]
**jwks** | Option<[**std::collections::HashMap<String, serde_json::Value>**](serde_json::Value.md)> |  | [optional]
**post_logout_redirect_uris** | Option<**Vec<String>**> |  | [optional]
**initiate_login_uri** | Option<**String**> |  | [optional]
**scope** | Option<**String**> | Space-separated registered scopes. | [optional]
**id_token_signed_response_alg** | Option<**String**> | Only when not RS256. | [optional]
**request_object_signing_alg** | Option<**String**> |  | [optional]
**token_endpoint_auth_signing_alg** | Option<**String**> |  | [optional]
**default_max_age** | Option<**i32**> |  | [optional]
**require_auth_time** | Option<**bool**> | Only when true. | [optional]
**default_acr_values** | Option<**Vec<String>**> |  | [optional]
**frontchannel_logout_uri** | Option<**String**> |  | [optional]
**frontchannel_logout_session_required** | Option<**bool**> | Only when true. | [optional]
**backchannel_logout_uri** | Option<**String**> |  | [optional]
**backchannel_logout_session_required** | Option<**bool**> | Only when true. | [optional]
**audience_uris** | Option<**Vec<String>**> | RFC 8707 resource indicators the client may request: at most 20 absolute https URLs without a fragment (http only for localhost). A registration with any other value is refused with invalid_client_metadata. | [optional]
**authorization_details_types** | Option<**Vec<String>**> | RFC 9396 §10: the authorization details types that the client may request. Only when it has any. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


