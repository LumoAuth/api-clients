# IntrospectResponseSubjectOrigin

Only for a token that an agent holds for a user from your identity provider: the outside issuer and the subject as that issuer signed them.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**iss** | **string** |  | [optional] [default to undefined]
**sub** | **string** |  | [optional] [default to undefined]

## Example

```typescript
import { IntrospectResponseSubjectOrigin } from '@lumoauth/api-client';

const instance: IntrospectResponseSubjectOrigin = {
    iss,
    sub,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
