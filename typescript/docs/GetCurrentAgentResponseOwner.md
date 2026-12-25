# GetCurrentAgentResponseOwner

Present when the principal is an agent: the user who is responsible for the agent, the one whom a request without on_behalf_of reaches. `null` when the agent has no owner in this organization. It holds the id only, never a name or an address.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **string** | The user id, as accepted in on_behalf_of. | [optional] [default to undefined]

## Example

```typescript
import { GetCurrentAgentResponseOwner } from '@lumoauth/api-client';

const instance: GetCurrentAgentResponseOwner = {
    id,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
