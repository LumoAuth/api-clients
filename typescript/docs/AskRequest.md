# AskRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**action** | **string** | The action to authorize. | [optional] [default to undefined]
**context** | **object** | Optional resource/attribute context for the decision. | [optional] [default to undefined]
**amount** | **string** | What the call is worth, as a decimal string. Required for an action that has an amount limit. Used by limit rules only. | [optional] [default to undefined]
**currency** | **string** | ISO 4217 code of amount. | [optional] [default to undefined]
**on_behalf_of** | **string** | The user whom the agent acts for (id or email). Used by limit rules with the scope user. | [optional] [default to undefined]
**audit** | **string** | Which decisions go to the audit log. denials (default): refusals only. always: allowed decisions too (agent.capability_check_allowed), for a tool-call hook that wants every decision on record. | [optional] [default to Audit_DENIALS]
**task_id** | **string** | Agent callers: the task that this question belongs to. Limit rules per task count by it, and it is kept on the action record, so the records of one task can be read together. A value of another form is refused with 400 invalid_request and field task_id. | [optional] [default to undefined]
**arguments_digest** | **string** | Agent callers: SHA-256 of the arguments of the call that the question is about. Only the digest is kept, on the action record. | [optional] [default to undefined]

## Example

```typescript
import { AskRequest } from '@lumoauth/api-client';

const instance: AskRequest = {
    action,
    context,
    amount,
    currency,
    on_behalf_of,
    audit,
    task_id,
    arguments_digest,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
