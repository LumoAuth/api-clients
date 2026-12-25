# AgentApprovalRedeemResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**redeemed** | **boolean** |  | [optional] [default to undefined]
**agent_id** | **string** |  | [optional] [default to undefined]
**task_id** | **string** |  | [optional] [default to undefined]
**authorization_details** | **object** | What was approved; absent for a request without a structured action. | [optional] [default to undefined]
**call_sha256** | **string** |  | [optional] [default to undefined]
**amount** | **string** |  | [optional] [default to undefined]
**currency** | **string** |  | [optional] [default to undefined]
**use** | **number** |  | [optional] [default to undefined]
**max_uses** | **number** |  | [optional] [default to undefined]
**uses_remaining** | **number** |  | [optional] [default to undefined]
**expires_at** | **string** | Until when the remaining uses can be redeemed. | [optional] [default to undefined]

## Example

```typescript
import { AgentApprovalRedeemResponse } from '@lumoauth/api-client';

const instance: AgentApprovalRedeemResponse = {
    redeemed,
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
