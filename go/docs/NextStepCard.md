# NextStepCard

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Key** | **string** | Stable name of the card. Use it to tell cards apart between calls. | 
**Kind** | **string** |  | 
**Title** | **string** |  | 
**Body** | **string** |  | 
**Cause** | Pointer to **NullableString** | Why LumoAuth refused the request. | [optional] 
**Fix** | Pointer to **NullableString** | What to change. | [optional] 
**Facts** | [**[]NextStepCardFactsInner**](NextStepCardFactsInner.md) |  | 
**Action** | Pointer to [**NullableNextStepCardAction**](NextStepCardAction.md) |  | [optional] 
**SecondaryAction** | Pointer to [**NullableNextStepCardSecondaryAction**](NextStepCardSecondaryAction.md) |  | [optional] 
**DocsUrl** | Pointer to **NullableString** |  | [optional] 
**Subject** | Pointer to [**NullableNextStepCardSubject**](NextStepCardSubject.md) |  | [optional] 
**At** | Pointer to **NullableTime** |  | [optional] 

## Methods

### NewNextStepCard

`func NewNextStepCard(key string, kind string, title string, body string, facts []NextStepCardFactsInner, ) *NextStepCard`

NewNextStepCard instantiates a new NextStepCard object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewNextStepCardWithDefaults

`func NewNextStepCardWithDefaults() *NextStepCard`

NewNextStepCardWithDefaults instantiates a new NextStepCard object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetKey

`func (o *NextStepCard) GetKey() string`

GetKey returns the Key field if non-nil, zero value otherwise.

### GetKeyOk

`func (o *NextStepCard) GetKeyOk() (*string, bool)`

GetKeyOk returns a tuple with the Key field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetKey

`func (o *NextStepCard) SetKey(v string)`

SetKey sets Key field to given value.


### GetKind

`func (o *NextStepCard) GetKind() string`

GetKind returns the Kind field if non-nil, zero value otherwise.

### GetKindOk

`func (o *NextStepCard) GetKindOk() (*string, bool)`

GetKindOk returns a tuple with the Kind field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetKind

`func (o *NextStepCard) SetKind(v string)`

SetKind sets Kind field to given value.


### GetTitle

`func (o *NextStepCard) GetTitle() string`

GetTitle returns the Title field if non-nil, zero value otherwise.

### GetTitleOk

`func (o *NextStepCard) GetTitleOk() (*string, bool)`

GetTitleOk returns a tuple with the Title field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTitle

`func (o *NextStepCard) SetTitle(v string)`

SetTitle sets Title field to given value.


### GetBody

`func (o *NextStepCard) GetBody() string`

GetBody returns the Body field if non-nil, zero value otherwise.

### GetBodyOk

`func (o *NextStepCard) GetBodyOk() (*string, bool)`

GetBodyOk returns a tuple with the Body field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetBody

`func (o *NextStepCard) SetBody(v string)`

SetBody sets Body field to given value.


### GetCause

`func (o *NextStepCard) GetCause() string`

GetCause returns the Cause field if non-nil, zero value otherwise.

### GetCauseOk

`func (o *NextStepCard) GetCauseOk() (*string, bool)`

GetCauseOk returns a tuple with the Cause field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCause

`func (o *NextStepCard) SetCause(v string)`

SetCause sets Cause field to given value.

### HasCause

`func (o *NextStepCard) HasCause() bool`

HasCause returns a boolean if a field has been set.

### SetCauseNil

`func (o *NextStepCard) SetCauseNil(b bool)`

 SetCauseNil sets the value for Cause to be an explicit nil

### UnsetCause
`func (o *NextStepCard) UnsetCause()`

UnsetCause ensures that no value is present for Cause, not even an explicit nil
### GetFix

`func (o *NextStepCard) GetFix() string`

GetFix returns the Fix field if non-nil, zero value otherwise.

### GetFixOk

`func (o *NextStepCard) GetFixOk() (*string, bool)`

GetFixOk returns a tuple with the Fix field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFix

`func (o *NextStepCard) SetFix(v string)`

SetFix sets Fix field to given value.

### HasFix

`func (o *NextStepCard) HasFix() bool`

HasFix returns a boolean if a field has been set.

### SetFixNil

`func (o *NextStepCard) SetFixNil(b bool)`

 SetFixNil sets the value for Fix to be an explicit nil

### UnsetFix
`func (o *NextStepCard) UnsetFix()`

UnsetFix ensures that no value is present for Fix, not even an explicit nil
### GetFacts

`func (o *NextStepCard) GetFacts() []NextStepCardFactsInner`

GetFacts returns the Facts field if non-nil, zero value otherwise.

### GetFactsOk

`func (o *NextStepCard) GetFactsOk() (*[]NextStepCardFactsInner, bool)`

GetFactsOk returns a tuple with the Facts field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFacts

`func (o *NextStepCard) SetFacts(v []NextStepCardFactsInner)`

SetFacts sets Facts field to given value.


### GetAction

`func (o *NextStepCard) GetAction() NextStepCardAction`

GetAction returns the Action field if non-nil, zero value otherwise.

### GetActionOk

`func (o *NextStepCard) GetActionOk() (*NextStepCardAction, bool)`

GetActionOk returns a tuple with the Action field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAction

`func (o *NextStepCard) SetAction(v NextStepCardAction)`

SetAction sets Action field to given value.

### HasAction

`func (o *NextStepCard) HasAction() bool`

HasAction returns a boolean if a field has been set.

### SetActionNil

`func (o *NextStepCard) SetActionNil(b bool)`

 SetActionNil sets the value for Action to be an explicit nil

### UnsetAction
`func (o *NextStepCard) UnsetAction()`

UnsetAction ensures that no value is present for Action, not even an explicit nil
### GetSecondaryAction

`func (o *NextStepCard) GetSecondaryAction() NextStepCardSecondaryAction`

GetSecondaryAction returns the SecondaryAction field if non-nil, zero value otherwise.

### GetSecondaryActionOk

`func (o *NextStepCard) GetSecondaryActionOk() (*NextStepCardSecondaryAction, bool)`

GetSecondaryActionOk returns a tuple with the SecondaryAction field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSecondaryAction

`func (o *NextStepCard) SetSecondaryAction(v NextStepCardSecondaryAction)`

SetSecondaryAction sets SecondaryAction field to given value.

### HasSecondaryAction

`func (o *NextStepCard) HasSecondaryAction() bool`

HasSecondaryAction returns a boolean if a field has been set.

### SetSecondaryActionNil

`func (o *NextStepCard) SetSecondaryActionNil(b bool)`

 SetSecondaryActionNil sets the value for SecondaryAction to be an explicit nil

### UnsetSecondaryAction
`func (o *NextStepCard) UnsetSecondaryAction()`

UnsetSecondaryAction ensures that no value is present for SecondaryAction, not even an explicit nil
### GetDocsUrl

`func (o *NextStepCard) GetDocsUrl() string`

GetDocsUrl returns the DocsUrl field if non-nil, zero value otherwise.

### GetDocsUrlOk

`func (o *NextStepCard) GetDocsUrlOk() (*string, bool)`

GetDocsUrlOk returns a tuple with the DocsUrl field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetDocsUrl

`func (o *NextStepCard) SetDocsUrl(v string)`

SetDocsUrl sets DocsUrl field to given value.

### HasDocsUrl

`func (o *NextStepCard) HasDocsUrl() bool`

HasDocsUrl returns a boolean if a field has been set.

### SetDocsUrlNil

`func (o *NextStepCard) SetDocsUrlNil(b bool)`

 SetDocsUrlNil sets the value for DocsUrl to be an explicit nil

### UnsetDocsUrl
`func (o *NextStepCard) UnsetDocsUrl()`

UnsetDocsUrl ensures that no value is present for DocsUrl, not even an explicit nil
### GetSubject

`func (o *NextStepCard) GetSubject() NextStepCardSubject`

GetSubject returns the Subject field if non-nil, zero value otherwise.

### GetSubjectOk

`func (o *NextStepCard) GetSubjectOk() (*NextStepCardSubject, bool)`

GetSubjectOk returns a tuple with the Subject field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSubject

`func (o *NextStepCard) SetSubject(v NextStepCardSubject)`

SetSubject sets Subject field to given value.

### HasSubject

`func (o *NextStepCard) HasSubject() bool`

HasSubject returns a boolean if a field has been set.

### SetSubjectNil

`func (o *NextStepCard) SetSubjectNil(b bool)`

 SetSubjectNil sets the value for Subject to be an explicit nil

### UnsetSubject
`func (o *NextStepCard) UnsetSubject()`

UnsetSubject ensures that no value is present for Subject, not even an explicit nil
### GetAt

`func (o *NextStepCard) GetAt() time.Time`

GetAt returns the At field if non-nil, zero value otherwise.

### GetAtOk

`func (o *NextStepCard) GetAtOk() (*time.Time, bool)`

GetAtOk returns a tuple with the At field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAt

`func (o *NextStepCard) SetAt(v time.Time)`

SetAt sets At field to given value.

### HasAt

`func (o *NextStepCard) HasAt() bool`

HasAt returns a boolean if a field has been set.

### SetAtNil

`func (o *NextStepCard) SetAtNil(b bool)`

 SetAtNil sets the value for At to be an explicit nil

### UnsetAt
`func (o *NextStepCard) UnsetAt()`

UnsetAt ensures that no value is present for At, not even an explicit nil

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


