# McpServerToolAuthorizeResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**allowed** | **boolean** |  | [optional] [default to undefined]
**reason** | **string** |  | [optional] [default to undefined]
**max_age** | **number** | Single form, allowed answers: seconds for which the MCP server may reuse this answer. 0 when a limit rule counted the call: ask again for every call. | [optional] [default to undefined]
**limit** | **object** | With reason limit_exceeded: the rule that refused the call (limit_id, rule, reason, action, scope, window, …). | [optional] [default to undefined]
**retry_after** | **number** | With reason limit_exceeded: seconds until the window of the rule ends. | [optional] [default to undefined]
**message** | **string** | With reason limit_exceeded: one sentence for the caller. | [optional] [default to undefined]
**needs_approval** | **boolean** | With reason limit_exceeded: the rule sends a call above the ceiling to a person. | [optional] [default to undefined]
**tier** | **string** | The kind of the tool: one of the six kinds of the LumoAuth Guard. | [optional] [default to undefined]
**effect** | **string** |  | [optional] [default to undefined]
**subject** | **object** |  | [optional] [default to undefined]
**resource** | **object** |  | [optional] [default to undefined]
**decisions** | **object** | List form only: tool name to {allowed, reason, tier, effect}. | [optional] [default to undefined]

## Example

```typescript
import { McpServerToolAuthorizeResponse } from '@lumoauth/api-client';

const instance: McpServerToolAuthorizeResponse = {
    allowed,
    reason,
    max_age,
    limit,
    retry_after,
    message,
    needs_approval,
    tier,
    effect,
    subject,
    resource,
    decisions,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
