# # CreateApprovalRequestAuthorizationDetails

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**type** | **string** | Required. The resource that the action is on. | [optional]
**actions** | **string[]** |  | [optional]
**identifier** | **string** |  | [optional]
**amount** | **string** | Decimal string, greater than zero, no more decimal places than the currency has. A JSON number is refused. | [optional]
**currency** | **string** | ISO 4217 code in upper case. Required with amount. | [optional]
**maxUses** | **int** | How often the approval may be redeemed. | [optional] [default to 1]
**callSha256** | **string** | Digest of the exact call. The approval is then redeemable for that call only. | [optional]

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
