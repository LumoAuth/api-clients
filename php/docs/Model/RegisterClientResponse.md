# # RegisterClientResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**clientId** | **string** |  |
**clientSecret** | **string** | Plaintext secret, shown once (confidential clients only). | [optional]
**clientSecretExpiresAt** | **int** | Unix seconds; 0 &#x3D; never expires (confidential clients only). | [optional]
**clientIdIssuedAt** | **int** | Unix seconds. |
**registrationAccessToken** | **string** | Bearer token for the client configuration endpoint, shown once. | [optional]
**registrationClientUri** | **string** |  | [optional]
**clientName** | **string** |  |
**redirectUris** | **string[]** |  |
**responseTypes** | **string[]** |  |
**grantTypes** | **string[]** |  |
**applicationType** | **string** |  |
**tokenEndpointAuthMethod** | **string** |  |
**contacts** | **string[]** |  | [optional]
**clientUri** | **string** |  | [optional]
**logoUri** | **string** |  | [optional]
**policyUri** | **string** |  | [optional]
**tosUri** | **string** |  | [optional]
**jwksUri** | **string** |  | [optional]
**jwks** | **array<string,mixed>** |  | [optional]
**postLogoutRedirectUris** | **string[]** |  | [optional]
**initiateLoginUri** | **string** |  | [optional]
**scope** | **string** | Space-separated registered scopes. | [optional]
**idTokenSignedResponseAlg** | **string** | Only when not RS256. | [optional]
**requestObjectSigningAlg** | **string** |  | [optional]
**tokenEndpointAuthSigningAlg** | **string** |  | [optional]
**defaultMaxAge** | **int** |  | [optional]
**requireAuthTime** | **bool** | Only when true. | [optional]
**defaultAcrValues** | **string[]** |  | [optional]
**frontchannelLogoutUri** | **string** |  | [optional]
**frontchannelLogoutSessionRequired** | **bool** | Only when true. | [optional]
**backchannelLogoutUri** | **string** |  | [optional]
**backchannelLogoutSessionRequired** | **bool** | Only when true. | [optional]
**audienceUris** | **string[]** | RFC 8707 resource indicators the client may request: at most 20 absolute https URLs without a fragment (http only for localhost). A registration with any other value is refused with invalid_client_metadata. | [optional]
**authorizationDetailsTypes** | **string[]** | RFC 9396 §10: the authorization details types that the client may request. Only when it has any. | [optional]

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
