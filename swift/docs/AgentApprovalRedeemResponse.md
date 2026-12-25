# AgentApprovalRedeemResponse

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**redeemed** | **Bool** |  | [optional] 
**agentId** | **String** |  | [optional] 
**taskId** | **String** |  | [optional] 
**authorizationDetails** | **AnyCodable** | What was approved; absent for a request without a structured action. | [optional] 
**callSha256** | **String** |  | [optional] 
**amount** | **String** |  | [optional] 
**currency** | **String** |  | [optional] 
**use** | **Int** |  | [optional] 
**maxUses** | **Int** |  | [optional] 
**usesRemaining** | **Int** |  | [optional] 
**expiresAt** | **Date** | Until when the remaining uses can be redeemed. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


