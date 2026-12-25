

# AdminActionRecordsExportResponse


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**manifest** | **Object** | format, version, org, exported_at, selection, count, first_seq, last_seq, records_digest. |  [optional] |
|**manifestJws** | **String** | JWS over the canonical JSON of manifest (typ lumo-action-records-export+jws). |  [optional] |
|**keys** | **Object** | The organization&#39;s action record keys (a JWK Set). |  [optional] |
|**records** | [**List&lt;AdminActionRecordsExportResponseRecordsItem&gt;**](AdminActionRecordsExportResponseRecordsItem.md) |  |  [optional] |



