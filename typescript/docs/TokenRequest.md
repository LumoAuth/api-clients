# TokenRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**grant_type** | **string** |  | [default to undefined]
**code** | **string** |  | [optional] [default to undefined]
**redirect_uri** | **string** |  | [optional] [default to undefined]
**code_verifier** | **string** |  | [optional] [default to undefined]
**refresh_token** | **string** |  | [optional] [default to undefined]
**device_code** | **string** |  | [optional] [default to undefined]
**auth_req_id** | **string** | CIBA: the auth_req_id that the backchannel authentication endpoint returned. | [optional] [default to undefined]
**scope** | **string** |  | [optional] [default to undefined]
**resource** | **string** | RFC 8707 resource indicator. Required with a Workload Authorization Grant: exactly one resource that the provider registration lists. | [optional] [default to undefined]
**authorization_details** | **string** | RFC 9396 §6, authorization_code, refresh_token and device_code grants: a JSON array of authorization details for this access token, each within one detail of the grant (same type and members, values that the grant holds). Without it the access token gets every detail of the grant; [] asks for none. Otherwise invalid_authorization_details. | [optional] [default to undefined]
**subject_token** | **string** | Token exchange (RFC 8693) | [optional] [default to undefined]
**subject_token_type** | **string** |  | [optional] [default to undefined]
**actor_token** | **string** |  | [optional] [default to undefined]
**actor_token_type** | **string** |  | [optional] [default to undefined]
**requested_token_type** | **string** | Token exchange: the token type asked for. urn:ietf:params:oauth:token-type:wag asks for a Workload Authorization Grant that names the requesting agent at the authorization server given in audience. | [optional] [default to undefined]
**audience** | **string** | Token exchange for an ID-JAG or a Workload Authorization Grant: the issuer identifier of the authorization server that the assertion is for. | [optional] [default to undefined]
**assertion** | **string** | JWT bearer grant: an ID-JAG (typ oauth-id-jag+jwt) or a Workload Authorization Grant (typ oauth-wag+jwt) | [optional] [default to undefined]
**client_id** | **string** | Required for a public client; a confidential client may authenticate with HTTP Basic instead. | [optional] [default to undefined]
**client_secret** | **string** | client_secret_post | [optional] [default to undefined]
**client_assertion_type** | **string** |  | [optional] [default to undefined]
**client_assertion** | **string** | private_key_jwt (RFC 7523) | [optional] [default to undefined]

## Example

```typescript
import { TokenRequest } from '@lumoauth/api-client';

const instance: TokenRequest = {
    grant_type,
    code,
    redirect_uri,
    code_verifier,
    refresh_token,
    device_code,
    auth_req_id,
    scope,
    resource,
    authorization_details,
    subject_token,
    subject_token_type,
    actor_token,
    actor_token_type,
    requested_token_type,
    audience,
    assertion,
    client_id,
    client_secret,
    client_assertion_type,
    client_assertion,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
