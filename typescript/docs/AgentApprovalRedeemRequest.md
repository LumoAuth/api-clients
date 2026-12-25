# AgentApprovalRedeemRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**call_sha256** | **string** | Digest of the exact call that is about to run: lower-case hex SHA-256 of the RFC 8785 canonical JSON of {\&quot;arguments\&quot;: &lt;arguments object&gt;, \&quot;name\&quot;: &lt;tool or action name&gt;}. Required when the approval is bound to a call. | [optional] [default to undefined]
**amount** | **string** | Amount of the call that is about to run. Required when the approval carries an amount and is not bound to a call. | [optional] [default to undefined]
**currency** | **string** |  | [optional] [default to undefined]

## Example

```typescript
import { AgentApprovalRedeemRequest } from '@lumoauth/api-client';

const instance: AgentApprovalRedeemRequest = {
    call_sha256,
    amount,
    currency,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
