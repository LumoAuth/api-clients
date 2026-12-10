# AuthorizationServerMetadata

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**issuer** | **String** |  | 
**authorization_endpoint** | **String** |  | 
**token_endpoint** | **String** |  | 
**response_types_supported** | **Vec<String>** |  | 
**jwks_uri** | **String** |  | 
**registration_endpoint** | Option<**String**> |  | [optional]
**scopes_supported** | Option<**Vec<String>**> | Standard OIDC scopes plus the organization's MCP scope vocabulary. | [optional]
**response_modes_supported** | Option<**Vec<String>**> |  | [optional]
**authorization_signing_alg_values_supported** | Option<**Vec<String>**> | JARM signing algorithms. | [optional]
**grant_types_supported** | Option<**Vec<String>**> |  | [optional]
**token_endpoint_auth_methods_supported** | Option<**Vec<String>**> |  | [optional]
**token_endpoint_auth_signing_alg_values_supported** | Option<**Vec<String>**> |  | [optional]
**service_documentation** | Option<**String**> |  | [optional]
**ui_locales_supported** | Option<**Vec<String>**> |  | [optional]
**revocation_endpoint** | Option<**String**> |  | [optional]
**revocation_endpoint_auth_methods_supported** | Option<**Vec<String>**> |  | [optional]
**introspection_endpoint** | Option<**String**> |  | [optional]
**introspection_endpoint_auth_methods_supported** | Option<**Vec<String>**> |  | [optional]
**code_challenge_methods_supported** | Option<**Vec<String>**> |  | [optional]
**authorization_response_iss_parameter_supported** | Option<**bool**> |  | [optional]
**request_parameter_supported** | Option<**bool**> |  | [optional]
**request_uri_parameter_supported** | Option<**bool**> |  | [optional]
**require_request_uri_registration** | Option<**bool**> |  | [optional]
**require_signed_request_object** | Option<**bool**> |  | [optional]
**request_object_signing_alg_values_supported** | Option<**Vec<String>**> |  | [optional]
**device_authorization_endpoint** | Option<**String**> |  | [optional]
**pushed_authorization_request_endpoint** | Option<**String**> |  | [optional]
**require_pushed_authorization_requests** | Option<**bool**> |  | [optional]
**dpop_signing_alg_values_supported** | Option<**Vec<String>**> |  | [optional]
**backchannel_authentication_endpoint** | Option<**String**> |  | [optional]
**backchannel_token_delivery_modes_supported** | Option<**Vec<String>**> |  | [optional]
**backchannel_user_code_parameter_supported** | Option<**bool**> |  | [optional]
**resource_indicators_supported** | Option<**bool**> |  | [optional]
**entity_profiles_supported** | Option<**Vec<String>**> |  | [optional]
**client_id_metadata_document_supported** | Option<**bool**> | Present (true) unless the organization switched Client ID Metadata Documents off. | [optional]
**protected_resources** | Option<**Vec<String>**> | Personal Agent Protocol: https://{domain} for each of the organization's Company domains, then the other resources that it offers personal agents. Only while the protocol is switched on, and only in the document of the issuer that the organization chose as its Company identifier. | [optional]
**authorization_grant_profiles_supported** | Option<**Vec<String>**> | Only when the organization accepts ID-JAGs (urn:ietf:params:oauth:grant-profile:id-jag) or Workload Authorization Grants (urn:ietf:params:oauth:grant-profile:wag). | [optional]
**authorization_details_types_supported** | Option<**Vec<String>**> | RFC 9396 §10: the organization's authorization details types, which its applications may request with authorization_details in a user sign-in. Only when the organization defined at least one. | [optional]
**op_policy_uri** | Option<**String**> | The Privacy policy URL of the organization's login page settings. Only when it is set. | [optional]
**op_tos_uri** | Option<**String**> | The Terms of service URL of the organization's login page settings. Only when it is set. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


