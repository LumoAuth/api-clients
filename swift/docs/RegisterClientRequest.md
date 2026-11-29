# RegisterClientRequest

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**redirectUris** | **[String]** |  | [optional] 
**clientName** | **String** |  | [optional] 
**grantTypes** | **[String]** |  | [optional] 
**responseTypes** | **[String]** |  | [optional] 
**tokenEndpointAuthMethod** | **String** |  | [optional] 
**scope** | **String** |  | [optional] 
**jwksUri** | **String** |  | [optional] 
**jwks** | **[String: AnyCodable]** |  | [optional] 
**applicationType** | **String** |  | [optional] 
**postLogoutRedirectUris** | **[String]** |  | [optional] 
**backchannelLogoutUri** | **String** |  | [optional] 
**frontchannelLogoutUri** | **String** |  | [optional] 
**clientUri** | **String** |  | [optional] 
**logoUri** | **String** |  | [optional] 
**policyUri** | **String** |  | [optional] 
**tosUri** | **String** |  | [optional] 
**contacts** | **[String]** |  | [optional] 
**authorizationDetailsTypes** | **[String]** | RFC 9396 §10: the organization&#39;s authorization details types that the client will request. A type that the organization does not define is refused (invalid_client_metadata). Stored only for a registration made with an API key that holds admin:clients:register; any other registration gets none (an administrator adds them), and the response shows what was registered. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


