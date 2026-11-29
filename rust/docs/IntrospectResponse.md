# IntrospectResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**active** | **bool** |  | 
**token_type** | Option<**String**> | Bearer for access tokens; refresh_token for refresh tokens. | [optional]
**scope** | Option<**String**> | Space-separated scopes. | [optional]
**client_id** | Option<**String**> |  | [optional]
**sub** | Option<**String**> | User id, or client_… / agent_… for non-user subjects. | [optional]
**username** | Option<**String**> | The user's e-mail address: only for a user token that carries the email scope (as UserInfo releases the address), opaque or JWT. | [optional]
**exp** | Option<**i32**> | Expiry, Unix seconds. | [optional]
**iat** | Option<**i32**> | Issued-at, Unix seconds. | [optional]
**nbf** | Option<**i32**> | Not-before, Unix seconds (JWT tokens only). | [optional]
**iss** | Option<**String**> | Issuer identifier of this organization. | [optional]
**aud** | Option<[**models::IntrospectResponseAud**](IntrospectResponse_aud.md)> |  | [optional]
**jti** | Option<**String**> | JWT id (JWT tokens only). | [optional]
**act** | Option<[**serde_json::Value**](.md)> | RFC 8693 actor of a delegated access token (token exchange, or a redeemed identity assertion), with earlier actors nested under `act`. JWT and opaque tokens. | [optional]
**authorization_details** | Option<[**Vec<std::collections::HashMap<String, serde_json::Value>>**](std::collections::HashMap.md)> | RFC 9396 §9.2: the authorization details of the token, when it has any: what the person approved in a user sign-in (for a refresh token, the whole grant; for an access token, what its token request asked for), or the approved request of an agent's just-in-time token. JWT and opaque tokens. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


