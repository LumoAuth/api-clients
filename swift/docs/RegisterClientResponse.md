# RegisterClientResponse

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**clientId** | **String** |  | 
**clientSecret** | **String** | Plaintext secret, shown once (confidential clients only). | [optional] 
**clientSecretExpiresAt** | **Int** | Unix seconds; 0 &#x3D; never expires (confidential clients only). | [optional] 
**clientIdIssuedAt** | **Int** | Unix seconds. | 
**registrationAccessToken** | **String** | Bearer token for the client configuration endpoint, shown once. | [optional] 
**registrationClientUri** | **String** |  | [optional] 
**clientName** | **String** |  | 
**redirectUris** | **[String]** |  | 
**responseTypes** | **[String]** |  | 
**grantTypes** | **[String]** |  | 
**applicationType** | **String** |  | 
**tokenEndpointAuthMethod** | **String** |  | 
**contacts** | **[String]** |  | [optional] 
**clientUri** | **String** |  | [optional] 
**logoUri** | **String** |  | [optional] 
**policyUri** | **String** |  | [optional] 
**tosUri** | **String** |  | [optional] 
**jwksUri** | **String** |  | [optional] 
**jwks** | **[String: AnyCodable]** |  | [optional] 
**postLogoutRedirectUris** | **[String]** |  | [optional] 
**initiateLoginUri** | **String** |  | [optional] 
**scope** | **String** | Space-separated registered scopes. | [optional] 
**idTokenSignedResponseAlg** | **String** | Only when not RS256. | [optional] 
**requestObjectSigningAlg** | **String** |  | [optional] 
**tokenEndpointAuthSigningAlg** | **String** |  | [optional] 
**defaultMaxAge** | **Int** |  | [optional] 
**requireAuthTime** | **Bool** | Only when true. | [optional] 
**defaultAcrValues** | **[String]** |  | [optional] 
**frontchannelLogoutUri** | **String** |  | [optional] 
**frontchannelLogoutSessionRequired** | **Bool** | Only when true. | [optional] 
**backchannelLogoutUri** | **String** |  | [optional] 
**backchannelLogoutSessionRequired** | **Bool** | Only when true. | [optional] 
**audienceUris** | **[String]** | RFC 8707 resource indicators the client may request: at most 20 absolute https URLs without a fragment (http only for localhost). A registration with any other value is refused with invalid_client_metadata. | [optional] 
**authorizationDetailsTypes** | **[String]** | RFC 9396 §10: the authorization details types that the client may request. Only when it has any. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


