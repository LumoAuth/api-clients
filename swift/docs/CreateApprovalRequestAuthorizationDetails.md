# CreateApprovalRequestAuthorizationDetails

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**type** | **String** | Required. The resource that the action is on. | [optional] 
**actions** | **[String]** |  | [optional] 
**identifier** | **String** |  | [optional] 
**amount** | **String** | Decimal string, greater than zero, no more decimal places than the currency has. A JSON number is refused. | [optional] 
**currency** | **String** | ISO 4217 code in upper case. Required with amount. | [optional] 
**maxUses** | **Int** | How often the approval may be redeemed. | [optional] [default to 1]
**callSha256** | **String** | Digest of the exact call. The approval is then redeemable for that call only. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


