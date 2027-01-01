# IntrospectResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**active** | **boolean** |  | [default to undefined]
**token_type** | **string** | Bearer for access tokens; refresh_token for refresh tokens. | [optional] [default to undefined]
**scope** | **string** | Space-separated scopes. | [optional] [default to undefined]
**client_id** | **string** |  | [optional] [default to undefined]
**sub** | **string** | User id, or client_… / agent_… for non-user subjects. | [optional] [default to undefined]
**username** | **string** | The user\&#39;s e-mail address: only for a user token that carries the email scope (as UserInfo releases the address), opaque or JWT. | [optional] [default to undefined]
**exp** | **number** | Expiry, Unix seconds. | [optional] [default to undefined]
**iat** | **number** | Issued-at, Unix seconds. | [optional] [default to undefined]
**nbf** | **number** | Not-before, Unix seconds (JWT tokens only). | [optional] [default to undefined]
**iss** | **string** | Issuer identifier of this organization. | [optional] [default to undefined]
**aud** | [**IntrospectResponseAud**](IntrospectResponseAud.md) |  | [optional] [default to undefined]
**jti** | **string** | JWT id (JWT tokens only). | [optional] [default to undefined]
**act** | **object** | RFC 8693 actor of a delegated access token (token exchange, or a redeemed identity assertion), with earlier actors nested under &#x60;act&#x60;. JWT and opaque tokens. | [optional] [default to undefined]
**subject_origin** | [**IntrospectResponseSubjectOrigin**](IntrospectResponseSubjectOrigin.md) |  | [optional] [default to undefined]
**authorization_details** | **Array&lt;{ [key: string]: any; }&gt;** | RFC 9396 §9.2: the authorization details of the token, when it has any: what the person approved in a user sign-in (for a refresh token, the whole grant; for an access token, what its token request asked for), or the approved request of an agent\&#39;s just-in-time token. JWT and opaque tokens. | [optional] [default to undefined]

## Example

```typescript
import { IntrospectResponse } from '@lumoauth/api-client';

const instance: IntrospectResponse = {
    active,
    token_type,
    scope,
    client_id,
    sub,
    username,
    exp,
    iat,
    nbf,
    iss,
    aud,
    jti,
    act,
    subject_origin,
    authorization_details,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
