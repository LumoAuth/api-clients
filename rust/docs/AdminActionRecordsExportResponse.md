# AdminActionRecordsExportResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**manifest** | Option<[**serde_json::Value**](.md)> | format, version, org, exported_at, selection, count, first_seq, last_seq, records_digest. | [optional]
**manifest_jws** | Option<**String**> | JWS over the canonical JSON of manifest (typ lumo-action-records-export+jws). | [optional]
**keys** | Option<[**serde_json::Value**](.md)> | The organization's action record keys (a JWK Set). | [optional]
**records** | Option<[**Vec<models::AdminActionRecordsExportResponseRecordsItem>**](AdminActionRecordsExportResponseRecordsItem.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


