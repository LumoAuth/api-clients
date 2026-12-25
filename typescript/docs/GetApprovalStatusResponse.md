# GetApprovalStatusResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**approval_token** | **string** |  | [optional] [default to undefined]
**status** | **string** |  | [optional] [default to undefined]
**task_id** | **string** |  | [optional] [default to undefined]
**impact** | **string** |  | [optional] [default to undefined]
**reason** | **string** |  | [optional] [default to undefined]
**responded_at** | **string** |  | [optional] [default to undefined]
**approved_by** | [**GetApprovalStatusResponseApprovedBy**](GetApprovalStatusResponseApprovedBy.md) |  | [optional] [default to undefined]
**max_uses** | **number** | How often the approval may be redeemed. | [optional] [default to undefined]
**uses_remaining** | **number** |  | [optional] [default to undefined]
**redeemable_until** | **string** | Set once approved: until when the approval can be redeemed. | [optional] [default to undefined]

## Example

```typescript
import { GetApprovalStatusResponse } from '@lumoauth/api-client';

const instance: GetApprovalStatusResponse = {
    approval_token,
    status,
    task_id,
    impact,
    reason,
    responded_at,
    approved_by,
    max_uses,
    uses_remaining,
    redeemable_until,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
