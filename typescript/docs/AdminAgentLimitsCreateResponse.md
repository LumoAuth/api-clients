# AdminAgentLimitsCreateResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | **object** | A limit rule: limit_id, agent_id, action, scope, window, max_count, max_amount, currency, on_exceed, enabled, description (the rule as a sentence), created_at, updated_at, and what it has counted in the window that is running now: used_count, used_amount, window_ends_at. | [optional] [default to undefined]

## Example

```typescript
import { AdminAgentLimitsCreateResponse } from '@lumoauth/api-client';

const instance: AdminAgentLimitsCreateResponse = {
    data,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
