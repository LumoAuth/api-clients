# JitRedeemResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**redeemed** | Option<**bool**> |  | [optional]
**grant_id** | Option<**String**> |  | [optional]
**agent_id** | Option<**String**> |  | [optional]
**task_id** | Option<**String**> |  | [optional]
**authorization_details** | Option<[**serde_json::Value**](.md)> | What was approved. | [optional]
**call_sha256** | Option<**String**> |  | [optional]
**amount** | Option<**String**> |  | [optional]
**currency** | Option<**String**> |  | [optional]
**r#use** | Option<**i32**> | Number of this use, counted from 1. | [optional]
**max_uses** | Option<**i32**> | Absent for a grant without a use count. | [optional]
**uses_remaining** | Option<**i32**> | Absent for a grant without a use count. | [optional]
**expires_at** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


