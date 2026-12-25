# AdminAgentStopsRulesResponseDataItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **string** |  | [optional] [default to undefined]
**label** | **string** |  | [optional] [default to undefined]
**description** | **string** |  | [optional] [default to undefined]
**enabled** | **boolean** |  | [optional] [default to undefined]
**threshold** | **number** |  | [optional] [default to undefined]
**response** | **string** |  | [optional] [default to undefined]
**windowSeconds** | **number** |  | [optional] [default to undefined]
**_default** | [**AdminAgentStopsRulesResponseDataItemDefault**](AdminAgentStopsRulesResponseDataItemDefault.md) |  | [optional] [default to undefined]
**bounds** | [**AdminAgentStopsRulesResponseDataItemBounds**](AdminAgentStopsRulesResponseDataItemBounds.md) |  | [optional] [default to undefined]

## Example

```typescript
import { AdminAgentStopsRulesResponseDataItem } from '@lumoauth/api-client';

const instance: AdminAgentStopsRulesResponseDataItem = {
    name,
    label,
    description,
    enabled,
    threshold,
    response,
    windowSeconds,
    _default,
    bounds,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
