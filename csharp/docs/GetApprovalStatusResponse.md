# LumoAuth.ApiClient.Model.GetApprovalStatusResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ApprovalToken** | **string** |  | [optional] 
**Status** | **string** |  | [optional] 
**TaskId** | **string** |  | [optional] 
**Impact** | **string** |  | [optional] 
**Reason** | **string** |  | [optional] 
**RespondedAt** | **DateTime** |  | [optional] 
**ApprovedBy** | [**GetApprovalStatusResponseApprovedBy**](GetApprovalStatusResponseApprovedBy.md) |  | [optional] 
**MaxUses** | **int** | How often the approval may be redeemed. | [optional] 
**UsesRemaining** | **int** |  | [optional] 
**RedeemableUntil** | **DateTime?** | Set once approved: until when the approval can be redeemed. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

