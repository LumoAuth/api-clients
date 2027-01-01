# GetNextStepsResponseData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Main** | Pointer to [**NullableNextStepCard**](NextStepCard.md) |  | [optional] 
**Others** | Pointer to [**[]NextStepCard**](NextStepCard.md) |  | [optional] 
**GeneratedAt** | Pointer to **time.Time** |  | [optional] 

## Methods

### NewGetNextStepsResponseData

`func NewGetNextStepsResponseData() *GetNextStepsResponseData`

NewGetNextStepsResponseData instantiates a new GetNextStepsResponseData object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewGetNextStepsResponseDataWithDefaults

`func NewGetNextStepsResponseDataWithDefaults() *GetNextStepsResponseData`

NewGetNextStepsResponseDataWithDefaults instantiates a new GetNextStepsResponseData object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetMain

`func (o *GetNextStepsResponseData) GetMain() NextStepCard`

GetMain returns the Main field if non-nil, zero value otherwise.

### GetMainOk

`func (o *GetNextStepsResponseData) GetMainOk() (*NextStepCard, bool)`

GetMainOk returns a tuple with the Main field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMain

`func (o *GetNextStepsResponseData) SetMain(v NextStepCard)`

SetMain sets Main field to given value.

### HasMain

`func (o *GetNextStepsResponseData) HasMain() bool`

HasMain returns a boolean if a field has been set.

### SetMainNil

`func (o *GetNextStepsResponseData) SetMainNil(b bool)`

 SetMainNil sets the value for Main to be an explicit nil

### UnsetMain
`func (o *GetNextStepsResponseData) UnsetMain()`

UnsetMain ensures that no value is present for Main, not even an explicit nil
### GetOthers

`func (o *GetNextStepsResponseData) GetOthers() []NextStepCard`

GetOthers returns the Others field if non-nil, zero value otherwise.

### GetOthersOk

`func (o *GetNextStepsResponseData) GetOthersOk() (*[]NextStepCard, bool)`

GetOthersOk returns a tuple with the Others field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetOthers

`func (o *GetNextStepsResponseData) SetOthers(v []NextStepCard)`

SetOthers sets Others field to given value.

### HasOthers

`func (o *GetNextStepsResponseData) HasOthers() bool`

HasOthers returns a boolean if a field has been set.

### GetGeneratedAt

`func (o *GetNextStepsResponseData) GetGeneratedAt() time.Time`

GetGeneratedAt returns the GeneratedAt field if non-nil, zero value otherwise.

### GetGeneratedAtOk

`func (o *GetNextStepsResponseData) GetGeneratedAtOk() (*time.Time, bool)`

GetGeneratedAtOk returns a tuple with the GeneratedAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetGeneratedAt

`func (o *GetNextStepsResponseData) SetGeneratedAt(v time.Time)`

SetGeneratedAt sets GeneratedAt field to given value.

### HasGeneratedAt

`func (o *GetNextStepsResponseData) HasGeneratedAt() bool`

HasGeneratedAt returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


