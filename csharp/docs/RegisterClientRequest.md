# LumoAuth.ApiClient.Model.RegisterClientRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**RedirectUris** | **List&lt;string&gt;** |  | [optional] 
**ClientName** | **string** |  | [optional] 
**GrantTypes** | **List&lt;string&gt;** |  | [optional] 
**ResponseTypes** | **List&lt;string&gt;** |  | [optional] 
**TokenEndpointAuthMethod** | **string** |  | [optional] 
**Scope** | **string** |  | [optional] 
**JwksUri** | **string** |  | [optional] 
**Jwks** | **Dictionary&lt;string, Object&gt;** |  | [optional] 
**ApplicationType** | **string** |  | [optional] 
**PostLogoutRedirectUris** | **List&lt;string&gt;** |  | [optional] 
**BackchannelLogoutUri** | **string** |  | [optional] 
**FrontchannelLogoutUri** | **string** |  | [optional] 
**ClientUri** | **string** |  | [optional] 
**LogoUri** | **string** |  | [optional] 
**PolicyUri** | **string** |  | [optional] 
**TosUri** | **string** |  | [optional] 
**Contacts** | **List&lt;string&gt;** |  | [optional] 
**AuthorizationDetailsTypes** | **List&lt;string&gt;** | RFC 9396 §10: the organization&#39;s authorization details types that the client will request. A type that the organization does not define is refused (invalid_client_metadata). Stored only for a registration made with an API key that holds admin:clients:register; any other registration gets none (an administrator adds them), and the response shows what was registered. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

