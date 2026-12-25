# ActionRecordOutcome

For a record with the result pending: the answer that was recorded later. The record itself never changes. null while no answer is recorded, and for every other record.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**result** | **string** |  | [optional] [default to undefined]
**recordId** | **string** |  | [optional] [default to undefined]
**recordedAt** | **string** |  | [optional] [default to undefined]

## Example

```typescript
import { ActionRecordOutcome } from '@lumoauth/api-client';

const instance: ActionRecordOutcome = {
    result,
    recordId,
    recordedAt,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
