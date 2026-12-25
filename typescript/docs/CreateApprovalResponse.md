# CreateApprovalResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**approval_token** | **string** |  | [optional] [default to undefined]
**status** | **string** |  | [optional] [default to undefined]
**expires_at** | **string** |  | [optional] [default to undefined]
**task_id** | **string** |  | [optional] [default to undefined]
**impact** | **string** |  | [optional] [default to undefined]
**delivery** | **Array&lt;string&gt;** | Where the request went: &#x60;push&#x60; (the LumoAuth app), &#x60;slack&#x60;, &#x60;discord&#x60;, &#x60;inbox&#x60; (the owner\&#39;s approvals inbox in the portal; only for a request without on_behalf_of). | [optional] [default to undefined]
**approval_url** | **string** | Only for a request without on_behalf_of: the page where the owner answers after signing in. The address carries no credential; show it to the person who runs the agent. | [optional] [default to undefined]

## Example

```typescript
import { CreateApprovalResponse } from '@lumoauth/api-client';

const instance: CreateApprovalResponse = {
    approval_token,
    status,
    expires_at,
    task_id,
    impact,
    delivery,
    approval_url,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
