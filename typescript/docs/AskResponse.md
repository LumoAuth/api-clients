# AskResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**allowed** | **boolean** |  | [optional] [default to undefined]
**action** | **string** |  | [optional] [default to undefined]
**context** | **object** |  | [optional] [default to undefined]
**reason** | **string** |  | [optional] [default to undefined]
**decided_by** | **string** | Which check produced the answer. Always pdp for a user caller. limit: a limit rule of the organization refused a use that the capability check allowed. | [optional] [default to undefined]
**limit** | **object** | Only with decided_by limit: the rule (limit_id, rule, reason, action, scope, window, on_exceed, max_count, used_count, max_amount, used_amount, currency, window_ends_at). | [optional] [default to undefined]
**retry_after** | **number** | Only with decided_by limit: seconds until the window ends (also in the Retry-After header); null for a limit per task. | [optional] [default to undefined]
**needs_approval** | **boolean** | Only with decided_by limit: the rule sends a use above the ceiling to a person. Ask for an approval. | [optional] [default to undefined]
**audit_id** | **string** |  | [optional] [default to undefined]
**action_id** | **string** | Agent callers: the id of the signed action record of this decision. Also sent as the Lumo-Action-Id response header. Send it back as action_id in the tool-call report. | [optional] [default to undefined]

## Example

```typescript
import { AskResponse } from '@lumoauth/api-client';

const instance: AskResponse = {
    allowed,
    action,
    context,
    reason,
    decided_by,
    limit,
    retry_after,
    needs_approval,
    audit_id,
    action_id,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
