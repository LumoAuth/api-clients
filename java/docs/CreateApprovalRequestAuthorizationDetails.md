

# CreateApprovalRequestAuthorizationDetails

The action as facts. The approval card is built from this object, limit rules judge it and the redemption enforces it. Without it the request carries only the agent's own words (`reason`, `meta`).

## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**type** | **String** | Required. The resource that the action is on. |  [optional] |
|**actions** | **List&lt;String&gt;** |  |  [optional] |
|**identifier** | **String** |  |  [optional] |
|**amount** | **String** | Decimal string, greater than zero, no more decimal places than the currency has. A JSON number is refused. |  [optional] |
|**currency** | **String** | ISO 4217 code in upper case. Required with amount. |  [optional] |
|**maxUses** | **Integer** | How often the approval may be redeemed. |  [optional] |
|**callSha256** | **String** | Digest of the exact call. The approval is then redeemable for that call only. |  [optional] |



