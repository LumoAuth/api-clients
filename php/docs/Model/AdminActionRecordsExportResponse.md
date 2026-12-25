# # AdminActionRecordsExportResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**manifest** | **object** | format, version, org, exported_at, selection, count, first_seq, last_seq, records_digest. | [optional]
**manifestJws** | **string** | JWS over the canonical JSON of manifest (typ lumo-action-records-export+jws). | [optional]
**keys** | **object** | The organization&#39;s action record keys (a JWK Set). | [optional]
**records** | [**\LumoAuth\ApiClient\Model\AdminActionRecordsExportResponseRecordsItem[]**](AdminActionRecordsExportResponseRecordsItem.md) |  | [optional]

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
