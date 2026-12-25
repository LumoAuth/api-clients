# McpServerToolAuthorizeRequestActor

Single form, user subject: the agent that acts for the user (`act.sub` of the token), when the question is about the user. Limit rules are then counted for this agent, with the subject as the user.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**type** | **string** |  | [optional] [default to undefined]
**id** | **string** |  | [optional] [default to undefined]

## Example

```typescript
import { McpServerToolAuthorizeRequestActor } from '@lumoauth/api-client';

const instance: McpServerToolAuthorizeRequestActor = {
    type,
    id,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
