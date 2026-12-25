# AgentApprovalRedeemResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**redeemed** | Option<**bool**> |  | [optional]
**agent_id** | Option<**String**> |  | [optional]
**task_id** | Option<**String**> |  | [optional]
**authorization_details** | Option<[**serde_json::Value**](.md)> | What was approved; absent for a request without a structured action. | [optional]
**call_sha256** | Option<**String**> |  | [optional]
**amount** | Option<**String**> |  | [optional]
**currency** | Option<**String**> |  | [optional]
**r#use** | Option<**i32**> |  | [optional]
**max_uses** | Option<**i32**> |  | [optional]
**uses_remaining** | Option<**i32**> |  | [optional]
**expires_at** | Option<**String**> | Until when the remaining uses can be redeemed. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


