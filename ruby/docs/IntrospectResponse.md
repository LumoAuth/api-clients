# LumoAuthApiClient::IntrospectResponse

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **active** | **Boolean** |  |  |
| **token_type** | **String** | Bearer for access tokens; refresh_token for refresh tokens. | [optional] |
| **scope** | **String** | Space-separated scopes. | [optional] |
| **client_id** | **String** |  | [optional] |
| **sub** | **String** | User id, or client_… / agent_… for non-user subjects. | [optional] |
| **username** | **String** | The user&#39;s e-mail address: only for a user token that carries the email scope (as UserInfo releases the address), opaque or JWT. | [optional] |
| **exp** | **Integer** | Expiry, Unix seconds. | [optional] |
| **iat** | **Integer** | Issued-at, Unix seconds. | [optional] |
| **nbf** | **Integer** | Not-before, Unix seconds (JWT tokens only). | [optional] |
| **iss** | **String** | Issuer identifier of this organization. | [optional] |
| **aud** | [**IntrospectResponseAud**](IntrospectResponseAud.md) |  | [optional] |
| **jti** | **String** | JWT id (JWT tokens only). | [optional] |
| **act** | **Object** | RFC 8693 actor of a delegated access token (token exchange, or a redeemed identity assertion), with earlier actors nested under &#x60;act&#x60;. JWT and opaque tokens. | [optional] |
| **authorization_details** | **Array&lt;Hash&lt;String, Object&gt;&gt;** | RFC 9396 §9.2: the authorization details of the token, when it has any: what the person approved in a user sign-in (for a refresh token, the whole grant; for an access token, what its token request asked for), or the approved request of an agent&#39;s just-in-time token. JWT and opaque tokens. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::IntrospectResponse.new(
  active: null,
  token_type: Bearer,
  scope: openid profile,
  client_id: null,
  sub: null,
  username: null,
  exp: null,
  iat: null,
  nbf: null,
  iss: null,
  aud: null,
  jti: null,
  act: null,
  authorization_details: null
)
```

