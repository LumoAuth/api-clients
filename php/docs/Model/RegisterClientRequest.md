# # RegisterClientRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**redirectUris** | **string[]** |  | [optional]
**clientName** | **string** |  | [optional]
**grantTypes** | **string[]** |  | [optional]
**responseTypes** | **string[]** |  | [optional]
**tokenEndpointAuthMethod** | **string** |  | [optional]
**scope** | **string** |  | [optional]
**jwksUri** | **string** |  | [optional]
**jwks** | **array<string,mixed>** |  | [optional]
**applicationType** | **string** |  | [optional]
**postLogoutRedirectUris** | **string[]** |  | [optional]
**backchannelLogoutUri** | **string** |  | [optional]
**frontchannelLogoutUri** | **string** |  | [optional]
**clientUri** | **string** |  | [optional]
**logoUri** | **string** |  | [optional]
**policyUri** | **string** |  | [optional]
**tosUri** | **string** |  | [optional]
**contacts** | **string[]** |  | [optional]
**authorizationDetailsTypes** | **string[]** | RFC 9396 §10: the organization&#39;s authorization details types that the client will request. A type that the organization does not define is refused (invalid_client_metadata). Stored only for a registration made with an API key that holds admin:clients:register; any other registration gets none (an administrator adds them), and the response shows what was registered. | [optional]

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
