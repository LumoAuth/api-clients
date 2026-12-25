# AdminAgentStopsKillSwitchTestRunResponseData


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**passed** | **boolean** |  | [optional] [default to undefined]
**at** | **string** |  | [optional] [default to undefined]
**stop_ms** | **number** |  | [optional] [default to undefined]
**stop_id** | **number** | The stop of the test agent; its containment report is at /agent-stops/{stopId}. | [optional] [default to undefined]
**steps** | [**Array&lt;AdminAgentStopsKillSwitchTestRunResponseDataStepsItem&gt;**](AdminAgentStopsKillSwitchTestRunResponseDataStepsItem.md) |  | [optional] [default to undefined]

## Example

```typescript
import { AdminAgentStopsKillSwitchTestRunResponseData } from '@lumoauth/api-client';

const instance: AdminAgentStopsKillSwitchTestRunResponseData = {
    passed,
    at,
    stop_ms,
    stop_id,
    steps,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
