# AttentionFinding


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **number** |  | [default to undefined]
**type** | **string** | The kind of finding, for example &#x60;api_key.wide_access&#x60;. | [default to undefined]
**source** | **string** |  | [default to undefined]
**severity** | **string** |  | [default to undefined]
**status** | **string** |  | [default to undefined]
**title** | **string** |  | [default to undefined]
**why** | **string** | Why this kind of finding matters. | [optional] [default to undefined]
**watch** | **string** | What LumoAuth checks here. | [optional] [default to undefined]
**facts** | [**Array&lt;AttentionFindingFactsInner&gt;**](AttentionFindingFactsInner.md) |  | [default to undefined]
**subject** | [**AttentionFindingSubject**](AttentionFindingSubject.md) |  | [optional] [default to undefined]
**occurrences** | **number** |  | [optional] [default to undefined]
**drill** | **boolean** | True for a finding that a practice drill raised. | [optional] [default to undefined]
**firstSeenAt** | **string** |  | [optional] [default to undefined]
**lastSeenAt** | **string** |  | [optional] [default to undefined]
**closedAt** | **string** |  | [optional] [default to undefined]
**closedBy** | **string** |  | [optional] [default to undefined]
**resolution** | **string** | How the finding was closed, in words. | [optional] [default to undefined]
**mayAnswer** | **boolean** | True when this caller may answer the open finding. | [optional] [default to undefined]
**fix** | [**NextStepCardSecondaryAction**](NextStepCardSecondaryAction.md) |  | [optional] [default to undefined]
**remedies** | [**Array&lt;AttentionFindingRemediesInner&gt;**](AttentionFindingRemediesInner.md) |  | [default to undefined]
**portalUrl** | **string** |  | [optional] [default to undefined]

## Example

```typescript
import { AttentionFinding } from '@lumoauth/api-client';

const instance: AttentionFinding = {
    id,
    type,
    source,
    severity,
    status,
    title,
    why,
    watch,
    facts,
    subject,
    occurrences,
    drill,
    firstSeenAt,
    lastSeenAt,
    closedAt,
    closedBy,
    resolution,
    mayAnswer,
    fix,
    remedies,
    portalUrl,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
