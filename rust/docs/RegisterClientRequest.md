# RegisterClientRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**redirect_uris** | Option<**Vec<String>**> |  | [optional]
**client_name** | Option<**String**> |  | [optional]
**grant_types** | Option<**Vec<String>**> |  | [optional]
**response_types** | Option<**Vec<String>**> |  | [optional]
**token_endpoint_auth_method** | Option<**String**> |  | [optional]
**scope** | Option<**String**> |  | [optional]
**jwks_uri** | Option<**String**> |  | [optional]
**jwks** | Option<[**std::collections::HashMap<String, serde_json::Value>**](serde_json::Value.md)> |  | [optional]
**application_type** | Option<**String**> |  | [optional]
**post_logout_redirect_uris** | Option<**Vec<String>**> |  | [optional]
**backchannel_logout_uri** | Option<**String**> |  | [optional]
**frontchannel_logout_uri** | Option<**String**> |  | [optional]
**client_uri** | Option<**String**> |  | [optional]
**logo_uri** | Option<**String**> |  | [optional]
**policy_uri** | Option<**String**> |  | [optional]
**tos_uri** | Option<**String**> |  | [optional]
**contacts** | Option<**Vec<String>**> |  | [optional]
**authorization_details_types** | Option<**Vec<String>**> | RFC 9396 §10: the organization's authorization details types that the client will request. A type that the organization does not define is refused (invalid_client_metadata). Stored only for a registration made with an API key that holds admin:clients:register; any other registration gets none (an administrator adds them), and the response shows what was registered. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


