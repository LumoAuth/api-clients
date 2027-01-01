# GetAttentionSummaryResponseData


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**score** | **number** |  | [optional] [default to undefined]
**raise** | [**Array&lt;GetAttentionSummaryResponseDataRaiseItem&gt;**](GetAttentionSummaryResponseDataRaiseItem.md) |  | [optional] [default to undefined]
**clearWeeks** | **number** |  | [optional] [default to undefined]
**open** | [**GetAttentionSummaryResponseDataOpen**](GetAttentionSummaryResponseDataOpen.md) |  | [optional] [default to undefined]
**lastCheckedAt** | **string** |  | [optional] [default to undefined]
**checks** | **Array&lt;string&gt;** | What LumoAuth checks for this caller | [optional] [default to undefined]
**portalUrl** | **string** |  | [optional] [default to undefined]
**generatedAt** | **string** |  | [optional] [default to undefined]

## Example

```typescript
import { GetAttentionSummaryResponseData } from '@lumoauth/api-client';

const instance: GetAttentionSummaryResponseData = {
    score,
    raise,
    clearWeeks,
    open,
    lastCheckedAt,
    checks,
    portalUrl,
    generatedAt,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
