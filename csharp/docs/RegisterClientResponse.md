# LumoAuth.ApiClient.Model.RegisterClientResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ClientId** | **string** |  | 
**ClientSecret** | **string** | Plaintext secret, shown once (confidential clients only). | [optional] 
**ClientSecretExpiresAt** | **int** | Unix seconds; 0 &#x3D; never expires (confidential clients only). | [optional] 
**ClientIdIssuedAt** | **int** | Unix seconds. | 
**RegistrationAccessToken** | **string** | Bearer token for the client configuration endpoint, shown once. | [optional] 
**RegistrationClientUri** | **string** |  | [optional] 
**ClientName** | **string** |  | 
**RedirectUris** | **List&lt;string&gt;** |  | 
**ResponseTypes** | **List&lt;string&gt;** |  | 
**GrantTypes** | **List&lt;string&gt;** |  | 
**ApplicationType** | **string** |  | 
**TokenEndpointAuthMethod** | **string** |  | 
**Contacts** | **List&lt;string&gt;** |  | [optional] 
**ClientUri** | **string** |  | [optional] 
**LogoUri** | **string** |  | [optional] 
**PolicyUri** | **string** |  | [optional] 
**TosUri** | **string** |  | [optional] 
**JwksUri** | **string** |  | [optional] 
**Jwks** | **Dictionary&lt;string, Object&gt;** |  | [optional] 
**PostLogoutRedirectUris** | **List&lt;string&gt;** |  | [optional] 
**InitiateLoginUri** | **string** |  | [optional] 
**Scope** | **string** | Space-separated registered scopes. | [optional] 
**IdTokenSignedResponseAlg** | **string** | Only when not RS256. | [optional] 
**RequestObjectSigningAlg** | **string** |  | [optional] 
**TokenEndpointAuthSigningAlg** | **string** |  | [optional] 
**DefaultMaxAge** | **int** |  | [optional] 
**RequireAuthTime** | **bool** | Only when true. | [optional] 
**DefaultAcrValues** | **List&lt;string&gt;** |  | [optional] 
**FrontchannelLogoutUri** | **string** |  | [optional] 
**FrontchannelLogoutSessionRequired** | **bool** | Only when true. | [optional] 
**BackchannelLogoutUri** | **string** |  | [optional] 
**BackchannelLogoutSessionRequired** | **bool** | Only when true. | [optional] 
**AudienceUris** | **List&lt;string&gt;** | RFC 8707 resource indicators the client may request: at most 20 absolute https URLs without a fragment (http only for localhost). A registration with any other value is refused with invalid_client_metadata. | [optional] 
**AuthorizationDetailsTypes** | **List&lt;string&gt;** | RFC 9396 §10: the authorization details types that the client may request. Only when it has any. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

