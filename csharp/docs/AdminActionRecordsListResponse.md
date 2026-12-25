# LumoAuth.ApiClient.Model.AdminActionRecordsListResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Data** | [**List&lt;ActionRecord&gt;**](ActionRecord.md) |  | [optional] 
**NextBefore** | **int?** | Pass as &#x60;before&#x60; for the next older page; null on the last page. | [optional] 
**Waiting** | **int** | Records of the organization that are stored and do not have their position in the chain yet. They are not in &#x60;data&#x60;. Normally 0: a record waits only when the chain was busy at its decision, and then for a moment. | [optional] 
**ResourceType** | **string** |  | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

