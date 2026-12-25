# AdminActionRecordsExportResponseRecordsItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**seq** | **number** |  | [optional] [default to undefined]
**jws** | **string** | The signed record (typ lumo-action-record+jws). | [optional] [default to undefined]
**payload** | **string** | Only for a record that still waits for its signature: the canonical JSON. | [optional] [default to undefined]

## Example

```typescript
import { AdminActionRecordsExportResponseRecordsItem } from '@lumoauth/api-client';

const instance: AdminActionRecordsExportResponseRecordsItem = {
    seq,
    jws,
    payload,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
