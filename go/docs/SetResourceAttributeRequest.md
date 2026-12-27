# SetResourceAttributeRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Value** | **interface{}** | A value of the attribute&#39;s data type. Null clears the stored value; the default of the definition then applies. | 

## Methods

### NewSetResourceAttributeRequest

`func NewSetResourceAttributeRequest(value interface{}, ) *SetResourceAttributeRequest`

NewSetResourceAttributeRequest instantiates a new SetResourceAttributeRequest object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewSetResourceAttributeRequestWithDefaults

`func NewSetResourceAttributeRequestWithDefaults() *SetResourceAttributeRequest`

NewSetResourceAttributeRequestWithDefaults instantiates a new SetResourceAttributeRequest object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetValue

`func (o *SetResourceAttributeRequest) GetValue() interface{}`

GetValue returns the Value field if non-nil, zero value otherwise.

### GetValueOk

`func (o *SetResourceAttributeRequest) GetValueOk() (*interface{}, bool)`

GetValueOk returns a tuple with the Value field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetValue

`func (o *SetResourceAttributeRequest) SetValue(v interface{})`

SetValue sets Value field to given value.


### SetValueNil

`func (o *SetResourceAttributeRequest) SetValueNil(b bool)`

 SetValueNil sets the value for Value to be an explicit nil

### UnsetValue
`func (o *SetResourceAttributeRequest) UnsetValue()`

UnsetValue ensures that no value is present for Value, not even an explicit nil

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


