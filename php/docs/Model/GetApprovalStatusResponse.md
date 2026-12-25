# # GetApprovalStatusResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**approvalToken** | **string** |  | [optional]
**status** | **string** |  | [optional]
**taskId** | **string** |  | [optional]
**impact** | **string** |  | [optional]
**reason** | **string** |  | [optional]
**respondedAt** | **\DateTime** |  | [optional]
**approvedBy** | [**\LumoAuth\ApiClient\Model\GetApprovalStatusResponseApprovedBy**](GetApprovalStatusResponseApprovedBy.md) |  | [optional]
**maxUses** | **int** | How often the approval may be redeemed. | [optional]
**usesRemaining** | **int** |  | [optional]
**redeemableUntil** | **\DateTime** | Set once approved: until when the approval can be redeemed. | [optional]

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
