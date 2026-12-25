# CreateApprovalRequestAuthorizationDetails

The action as facts. The approval card is built from this object, limit rules judge it and the redemption enforces it. Without it the request carries only the agent\'s own words (`reason`, `meta`).

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**type** | **string** | Required. The resource that the action is on. | [optional] [default to undefined]
**actions** | **Array&lt;string&gt;** |  | [optional] [default to undefined]
**identifier** | **string** |  | [optional] [default to undefined]
**amount** | **string** | Decimal string, greater than zero, no more decimal places than the currency has. A JSON number is refused. | [optional] [default to undefined]
**currency** | **string** | ISO 4217 code in upper case. Required with amount. | [optional] [default to undefined]
**max_uses** | **number** | How often the approval may be redeemed. | [optional] [default to 1]
**call_sha256** | **string** | Digest of the exact call. The approval is then redeemable for that call only. | [optional] [default to undefined]

## Example

```typescript
import { CreateApprovalRequestAuthorizationDetails } from '@lumoauth/api-client';

const instance: CreateApprovalRequestAuthorizationDetails = {
    type,
    actions,
    identifier,
    amount,
    currency,
    max_uses,
    call_sha256,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
