# CreateApprovalRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**task_id** | **string** | Agent task identifier (&lt;&#x3D;128 chars). | [optional] [default to undefined]
**reason** | **string** | Human-readable action description (&lt;&#x3D;480 chars). | [optional] [default to undefined]
**impact** | **string** | One of low, medium, high, critical. | [optional] [default to undefined]
**on_behalf_of** | **string** | Leave it out (or send null) to ask the agent\&#39;s own owner: that form is on every plan, needs no delegation switch, always waits in the owner\&#39;s approvals inbox in the portal, and counts against the plan\&#39;s monthly agent approvals. A user id or email asks that user instead and needs \&quot;May act on behalf of users\&quot; on the agent, also when it names the owner. A request for the owner also goes to the owner\&#39;s LumoAuth app and to the organization\&#39;s Slack and Discord approval channels that have agent approvals switched on. | [optional] [default to undefined]
**expires_in** | **number** | Seconds the person has to answer (60-600, default 120). An integer outside the range is clamped. | [optional] [default to 120]
**authorization_details** | [**CreateApprovalRequestAuthorizationDetails**](CreateApprovalRequestAuthorizationDetails.md) |  | [optional] [default to undefined]
**meta** | [**CreateApprovalRequestMeta**](CreateApprovalRequestMeta.md) |  | [optional] [default to undefined]

## Example

```typescript
import { CreateApprovalRequest } from '@lumoauth/api-client';

const instance: CreateApprovalRequest = {
    task_id,
    reason,
    impact,
    on_behalf_of,
    expires_in,
    authorization_details,
    meta,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
