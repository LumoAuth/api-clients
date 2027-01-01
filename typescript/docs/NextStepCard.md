# NextStepCard


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**key** | **string** | Stable name of the card. Use it to tell cards apart between calls. | [default to undefined]
**kind** | **string** |  | [default to undefined]
**title** | **string** |  | [default to undefined]
**body** | **string** |  | [default to undefined]
**cause** | **string** | Why LumoAuth refused the request. | [optional] [default to undefined]
**fix** | **string** | What to change. | [optional] [default to undefined]
**facts** | [**Array&lt;NextStepCardFactsInner&gt;**](NextStepCardFactsInner.md) |  | [default to undefined]
**action** | [**NextStepCardAction**](NextStepCardAction.md) |  | [optional] [default to undefined]
**secondaryAction** | [**NextStepCardSecondaryAction**](NextStepCardSecondaryAction.md) |  | [optional] [default to undefined]
**docsUrl** | **string** |  | [optional] [default to undefined]
**subject** | [**NextStepCardSubject**](NextStepCardSubject.md) |  | [optional] [default to undefined]
**at** | **string** |  | [optional] [default to undefined]

## Example

```typescript
import { NextStepCard } from '@lumoauth/api-client';

const instance: NextStepCard = {
    key,
    kind,
    title,
    body,
    cause,
    fix,
    facts,
    action,
    secondaryAction,
    docsUrl,
    subject,
    at,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
