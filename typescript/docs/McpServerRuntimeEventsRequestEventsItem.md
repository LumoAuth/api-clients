# McpServerRuntimeEventsRequestEventsItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**type** | **string** |  | [default to undefined]
**reason** | **string** | &#x60;request_refused&#x60; only. | [optional] [default to undefined]
**tool** | **string** |  | [optional] [default to undefined]
**count** | **number** | &#x60;request_refused&#x60; only. | [optional] [default to undefined]
**action_id** | **string** | &#x60;tool_outcome&#x60; only: the &#x60;Lumo-Action-Id&#x60; of the decision that allowed the call. | [optional] [default to undefined]
**outcome** | **string** | &#x60;tool_outcome&#x60; only. | [optional] [default to undefined]
**duration_ms** | **number** | &#x60;tool_outcome&#x60; only: how long the tool ran. | [optional] [default to undefined]
**error_code** | **string** | &#x60;tool_outcome&#x60; only: a short code (1 to 64 letters, digits, \&quot;_\&quot;, \&quot;.\&quot;, \&quot;:\&quot; or \&quot;-\&quot;), never a message. | [optional] [default to undefined]

## Example

```typescript
import { McpServerRuntimeEventsRequestEventsItem } from '@lumoauth/api-client';

const instance: McpServerRuntimeEventsRequestEventsItem = {
    type,
    reason,
    tool,
    count,
    action_id,
    outcome,
    duration_ms,
    error_code,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
