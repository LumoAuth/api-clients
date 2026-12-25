

# GetApprovalStatusResponse


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**approvalToken** | **String** |  |  [optional] |
|**status** | **String** |  |  [optional] |
|**taskId** | **String** |  |  [optional] |
|**impact** | **String** |  |  [optional] |
|**reason** | **String** |  |  [optional] |
|**respondedAt** | **OffsetDateTime** |  |  [optional] |
|**approvedBy** | [**GetApprovalStatusResponseApprovedBy**](GetApprovalStatusResponseApprovedBy.md) |  |  [optional] |
|**maxUses** | **Integer** | How often the approval may be redeemed. |  [optional] |
|**usesRemaining** | **Integer** |  |  [optional] |
|**redeemableUntil** | **OffsetDateTime** | Set once approved: until when the approval can be redeemed. |  [optional] |



