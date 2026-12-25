# LumoAuth.ApiClient.Model.CreateApprovalRequestAuthorizationDetails
The action as facts. The approval card is built from this object, limit rules judge it and the redemption enforces it. Without it the request carries only the agent's own words (`reason`, `meta`).

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Type** | **string** | Required. The resource that the action is on. | [optional] 
**Actions** | **List&lt;string&gt;** |  | [optional] 
**Identifier** | **string** |  | [optional] 
**Amount** | **string** | Decimal string, greater than zero, no more decimal places than the currency has. A JSON number is refused. | [optional] 
**Currency** | **string** | ISO 4217 code in upper case. Required with amount. | [optional] 
**MaxUses** | **int** | How often the approval may be redeemed. | [optional] [default to 1]
**CallSha256** | **string** | Digest of the exact call. The approval is then redeemable for that call only. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

