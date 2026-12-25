# AdminActionRecordsListResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | Option<[**Vec<models::ActionRecord>**](ActionRecord.md)> |  | [optional]
**next_before** | Option<**i32**> | Pass as `before` for the next older page; null on the last page. | [optional]
**waiting** | Option<**i32**> | Records of the organization that are stored and do not have their position in the chain yet. They are not in `data`. Normally 0: a record waits only when the chain was busy at its decision, and then for a moment. | [optional]
**resource_type** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


