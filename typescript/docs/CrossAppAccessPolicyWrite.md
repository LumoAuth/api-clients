# CrossAppAccessPolicyWrite

Fields of POST /admin/cross-app-access/policies (clientId and targetAudience are required there) and PATCH /admin/cross-app-access/policies/{policyId} (only the fields that are sent change). An unknown field is refused.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**clientId** | **string** | client_id of one of the organization\&#39;s clients. | [optional] [default to undefined]
**targetAudience** | **string** | https issuer URL. One policy per client and target. | [optional] [default to undefined]
**targetClientId** | **string** | Required for an active policy, except for a client that is identified by a client ID metadata document. | [optional] [default to undefined]
**allowedScopes** | **Array&lt;string&gt;** |  | [optional] [default to undefined]
**active** | **boolean** |  | [optional] [default to true]

## Example

```typescript
import { CrossAppAccessPolicyWrite } from '@lumoauth/api-client';

const instance: CrossAppAccessPolicyWrite = {
    clientId,
    targetAudience,
    targetClientId,
    allowedScopes,
    active,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
