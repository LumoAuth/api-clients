# LumoAuth.ApiClient.Model.IntrospectResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Active** | **bool** |  | 
**TokenType** | **string** | Bearer for access tokens; refresh_token for refresh tokens. | [optional] 
**Scope** | **string** | Space-separated scopes. | [optional] 
**ClientId** | **string** |  | [optional] 
**Sub** | **string** | User id, or client_… / agent_… for non-user subjects. | [optional] 
**Username** | **string** | The user&#39;s e-mail address: only for a user token that carries the email scope (as UserInfo releases the address), opaque or JWT. | [optional] 
**Exp** | **int** | Expiry, Unix seconds. | [optional] 
**Iat** | **int** | Issued-at, Unix seconds. | [optional] 
**Nbf** | **int** | Not-before, Unix seconds (JWT tokens only). | [optional] 
**Iss** | **string** | Issuer identifier of this organization. | [optional] 
**Aud** | [**IntrospectResponseAud**](IntrospectResponseAud.md) |  | [optional] 
**Jti** | **string** | JWT id (JWT tokens only). | [optional] 
**Act** | **Object** | RFC 8693 actor of a delegated access token (token exchange, or a redeemed identity assertion), with earlier actors nested under &#x60;act&#x60;. JWT and opaque tokens. | [optional] 
**SubjectOrigin** | [**IntrospectResponseSubjectOrigin**](IntrospectResponseSubjectOrigin.md) |  | [optional] 
**AuthorizationDetails** | **List&lt;Dictionary&lt;string, Object&gt;&gt;** | RFC 9396 §9.2: the authorization details of the token, when it has any: what the person approved in a user sign-in (for a refresh token, the whole grant; for an access token, what its token request asked for), or the approved request of an agent&#39;s just-in-time token. JWT and opaque tokens. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

