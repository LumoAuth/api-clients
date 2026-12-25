# LumoAuth.ApiClient.Model.AdminActionRecordsExportResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Manifest** | **Object** | format, version, org, exported_at, selection, count, first_seq, last_seq, records_digest. | [optional] 
**ManifestJws** | **string** | JWS over the canonical JSON of manifest (typ lumo-action-records-export+jws). | [optional] 
**Keys** | **Object** | The organization&#39;s action record keys (a JWK Set). | [optional] 
**Records** | [**List&lt;AdminActionRecordsExportResponseRecordsItem&gt;**](AdminActionRecordsExportResponseRecordsItem.md) |  | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

