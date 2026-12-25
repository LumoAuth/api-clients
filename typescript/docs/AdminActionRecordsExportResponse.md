# AdminActionRecordsExportResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**manifest** | **object** | format, version, org, exported_at, selection, count, first_seq, last_seq, records_digest. | [optional] [default to undefined]
**manifest_jws** | **string** | JWS over the canonical JSON of manifest (typ lumo-action-records-export+jws). | [optional] [default to undefined]
**keys** | **object** | The organization\&#39;s action record keys (a JWK Set). | [optional] [default to undefined]
**records** | [**Array&lt;AdminActionRecordsExportResponseRecordsItem&gt;**](AdminActionRecordsExportResponseRecordsItem.md) |  | [optional] [default to undefined]

## Example

```typescript
import { AdminActionRecordsExportResponse } from '@lumoauth/api-client';

const instance: AdminActionRecordsExportResponse = {
    manifest,
    manifest_jws,
    keys,
    records,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
