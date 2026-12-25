# AdminActionRecordsExportResponse

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**manifest** | **AnyCodable** | format, version, org, exported_at, selection, count, first_seq, last_seq, records_digest. | [optional] 
**manifestJws** | **String** | JWS over the canonical JSON of manifest (typ lumo-action-records-export+jws). | [optional] 
**keys** | **AnyCodable** | The organization&#39;s action record keys (a JWK Set). | [optional] 
**records** | [AdminActionRecordsExportResponseRecordsItem] |  | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


