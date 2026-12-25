# ActionRecordOutcome

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Result** | Pointer to **string** |  | [optional] 
**RecordId** | Pointer to **string** |  | [optional] 
**RecordedAt** | Pointer to **time.Time** |  | [optional] 

## Methods

### NewActionRecordOutcome

`func NewActionRecordOutcome() *ActionRecordOutcome`

NewActionRecordOutcome instantiates a new ActionRecordOutcome object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewActionRecordOutcomeWithDefaults

`func NewActionRecordOutcomeWithDefaults() *ActionRecordOutcome`

NewActionRecordOutcomeWithDefaults instantiates a new ActionRecordOutcome object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetResult

`func (o *ActionRecordOutcome) GetResult() string`

GetResult returns the Result field if non-nil, zero value otherwise.

### GetResultOk

`func (o *ActionRecordOutcome) GetResultOk() (*string, bool)`

GetResultOk returns a tuple with the Result field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetResult

`func (o *ActionRecordOutcome) SetResult(v string)`

SetResult sets Result field to given value.

### HasResult

`func (o *ActionRecordOutcome) HasResult() bool`

HasResult returns a boolean if a field has been set.

### GetRecordId

`func (o *ActionRecordOutcome) GetRecordId() string`

GetRecordId returns the RecordId field if non-nil, zero value otherwise.

### GetRecordIdOk

`func (o *ActionRecordOutcome) GetRecordIdOk() (*string, bool)`

GetRecordIdOk returns a tuple with the RecordId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRecordId

`func (o *ActionRecordOutcome) SetRecordId(v string)`

SetRecordId sets RecordId field to given value.

### HasRecordId

`func (o *ActionRecordOutcome) HasRecordId() bool`

HasRecordId returns a boolean if a field has been set.

### GetRecordedAt

`func (o *ActionRecordOutcome) GetRecordedAt() time.Time`

GetRecordedAt returns the RecordedAt field if non-nil, zero value otherwise.

### GetRecordedAtOk

`func (o *ActionRecordOutcome) GetRecordedAtOk() (*time.Time, bool)`

GetRecordedAtOk returns a tuple with the RecordedAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRecordedAt

`func (o *ActionRecordOutcome) SetRecordedAt(v time.Time)`

SetRecordedAt sets RecordedAt field to given value.

### HasRecordedAt

`func (o *ActionRecordOutcome) HasRecordedAt() bool`

HasRecordedAt returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


