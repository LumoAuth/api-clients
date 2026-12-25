# # AdminActionRecordsListResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**\LumoAuth\ApiClient\Model\ActionRecord[]**](ActionRecord.md) |  | [optional]
**nextBefore** | **int** | Pass as &#x60;before&#x60; for the next older page; null on the last page. | [optional]
**waiting** | **int** | Records of the organization that are stored and do not have their position in the chain yet. They are not in &#x60;data&#x60;. Normally 0: a record waits only when the chain was busy at its decision, and then for a moment. | [optional]
**resourceType** | **string** |  | [optional]

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
