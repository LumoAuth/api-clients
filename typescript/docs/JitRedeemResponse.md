# JitRedeemResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**redeemed** | **boolean** |  | [optional] [default to undefined]
**grant_id** | **string** |  | [optional] [default to undefined]
**agent_id** | **string** |  | [optional] [default to undefined]
**task_id** | **string** |  | [optional] [default to undefined]
**authorization_details** | **object** | What was approved. | [optional] [default to undefined]
**call_sha256** | **string** |  | [optional] [default to undefined]
**amount** | **string** |  | [optional] [default to undefined]
**currency** | **string** |  | [optional] [default to undefined]
**use** | **number** | Number of this use, counted from 1. | [optional] [default to undefined]
**max_uses** | **number** | Absent for a grant without a use count. | [optional] [default to undefined]
**uses_remaining** | **number** | Absent for a grant without a use count. | [optional] [default to undefined]
**expires_at** | **string** |  | [optional] [default to undefined]

## Example

```typescript
import { JitRedeemResponse } from '@lumoauth/api-client';

const instance: JitRedeemResponse = {
    redeemed,
    grant_id,
    agent_id,
    task_id,
    authorization_details,
    call_sha256,
    amount,
    currency,
    use,
    max_uses,
    uses_remaining,
    expires_at,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
