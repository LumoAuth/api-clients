# CrossAppAccessPolicy

Lets one client obtain identity assertions for one authorization server.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **number** |  | [default to undefined]
**clientId** | **string** | client_id of the requesting client in this organization. | [default to undefined]
**targetAudience** | **string** | Issuer URL of the target authorization server. | [default to undefined]
**targetClientId** | **string** | The client ID that this client has at the target; the client_id of the assertions. | [default to undefined]
**allowedScopes** | **Array&lt;string&gt;** | The most that an assertion may carry; [] &#x3D; no scopes. | [default to undefined]
**active** | **boolean** |  | [default to undefined]
**createdAt** | **string** |  | [default to undefined]

## Example

```typescript
import { CrossAppAccessPolicy } from '@lumoauth/api-client';

const instance: CrossAppAccessPolicy = {
    id,
    clientId,
    targetAudience,
    targetClientId,
    allowedScopes,
    active,
    createdAt,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
