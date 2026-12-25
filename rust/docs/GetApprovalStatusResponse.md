# GetApprovalStatusResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**approval_token** | Option<**String**> |  | [optional]
**status** | Option<**String**> |  | [optional]
**task_id** | Option<**String**> |  | [optional]
**impact** | Option<**String**> |  | [optional]
**reason** | Option<**String**> |  | [optional]
**responded_at** | Option<**String**> |  | [optional]
**approved_by** | Option<[**models::GetApprovalStatusResponseApprovedBy**](GetApprovalStatusResponseApprovedBy.md)> |  | [optional]
**max_uses** | Option<**i32**> | How often the approval may be redeemed. | [optional]
**uses_remaining** | Option<**i32**> |  | [optional]
**redeemable_until** | Option<**String**> | Set once approved: until when the approval can be redeemed. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


