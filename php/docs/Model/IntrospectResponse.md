# # IntrospectResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**active** | **bool** |  |
**tokenType** | **string** | Bearer for access tokens; refresh_token for refresh tokens. | [optional]
**scope** | **string** | Space-separated scopes. | [optional]
**clientId** | **string** |  | [optional]
**sub** | **string** | User id, or client_… / agent_… for non-user subjects. | [optional]
**username** | **string** | The user&#39;s e-mail address: only for a user token that carries the email scope (as UserInfo releases the address), opaque or JWT. | [optional]
**exp** | **int** | Expiry, Unix seconds. | [optional]
**iat** | **int** | Issued-at, Unix seconds. | [optional]
**nbf** | **int** | Not-before, Unix seconds (JWT tokens only). | [optional]
**iss** | **string** | Issuer identifier of this organization. | [optional]
**aud** | [**\LumoAuth\ApiClient\Model\IntrospectResponseAud**](IntrospectResponseAud.md) |  | [optional]
**jti** | **string** | JWT id (JWT tokens only). | [optional]
**act** | **object** | RFC 8693 actor of a delegated access token (token exchange, or a redeemed identity assertion), with earlier actors nested under &#x60;act&#x60;. JWT and opaque tokens. | [optional]
**subjectOrigin** | [**\LumoAuth\ApiClient\Model\IntrospectResponseSubjectOrigin**](IntrospectResponseSubjectOrigin.md) |  | [optional]
**authorizationDetails** | **array<string,mixed>[]** | RFC 9396 §9.2: the authorization details of the token, when it has any: what the person approved in a user sign-in (for a refresh token, the whole grant; for an access token, what its token request asked for), or the approved request of an agent&#39;s just-in-time token. JWT and opaque tokens. | [optional]

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
